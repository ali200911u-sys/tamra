#![allow(dead_code, unused_imports, unused_variables, unused_mut)]
#![no_std]
#![no_main]

mod protocol;
mod vga;

use qet4_api as sys;
use qet4_api::FbInfo;
use protocol::*;

// ─────────────────────────────────────────────────────────────
//  Phase 36: Zero-Copy Framebuffer Helpers
// ─────────────────────────────────────────────────────────────

/// عنوان التعيين الافتراضي لذاكرة الشاشة في فضاء المستخدم
/// يجب أن يكون داخل [USER_CODE_BASE=0x8000_0000 , USER_SPACE_END=0xA000_0000)
/// FB = 3MB → 0x9800_0000 .. 0x9830_0000  ✅
const FB_VIRT_HINT: u64 = 0x9800_0000;

/// مؤشر عالمي لذاكرة الشاشة المعيَّنة مباشرة (null = وضع تقليدي)
static mut G_FB_PTR: *mut u32 = core::ptr::null_mut();
/// عرض السطر بالبكسلات (pitch / 4)
static mut G_PITCH_PX: usize = 0;

/// رسم مستطيل مباشرةً في ذاكرة الشاشة — O(w×h) كتابة RAM بدون syscall
#[inline(always)]
unsafe fn fill_rect_direct(x: u16, y: u16, w: u16, h: u16, r: u8, g: u8, b: u8) {
    let ptr = G_FB_PTR;
    let pitch = G_PITCH_PX;
    if ptr.is_null() || pitch == 0 { return; }
    let color: u32 = ((r as u32) << 16) | ((g as u32) << 8) | (b as u32);
    let x0 = x as usize;
    let y0 = y as usize;
    let x1 = x0 + w as usize;
    let y1 = y0 + h as usize;
    let mut row = y0;
    while row < y1 {
        let base = ptr.add(row * pitch + x0);
        let mut col = 0usize;
        while col < (x1 - x0) {
            base.add(col).write_volatile(color);
            col += 1;
        }
        row += 1;
    }
}

/// واجهة موحدة: مباشر إن أمكن، وإلا syscall تقليدي
#[inline(always)]
fn fill_rect(x: u16, y: u16, w: u16, h: u16, r: u8, g: u8, b: u8) {
    unsafe {
        if !G_FB_PTR.is_null() {
            fill_rect_direct(x, y, w, h, r, g, b);
        } else {
            sys::fill_fb_rect(x, y, w, h, r, g, b);
        }
    }
}

const BG:          (u8,u8,u8) = (0x08, 0x0C, 0x18);
const TASKBAR_BG:  (u8,u8,u8) = (0x00, 0x55, 0x99);
const DESK_BG:     (u8,u8,u8) = (0x08, 0x12, 0x28);
const WIN_BORDER_C:(u8,u8,u8) = (0x35, 0x38, 0x4A);
const WIN_BODY:    (u8,u8,u8) = (0x10, 0x14, 0x20);
const TEXT_WHITE:  (u8,u8,u8) = (0xFF, 0xFF, 0xFF);
const TEXT_CYAN:   (u8,u8,u8) = (0x00, 0xD4, 0xFF);

struct Window {
    x: u16, y: u16, w: u16, h: u16,
    owner_pid: u64,
    color: (u8,u8,u8),
    title: [u8; 48],
    title_len: u8,
}

impl Window {
    fn content_x(&self) -> u16 { self.x + 1 }
    fn content_y(&self) -> u16 { self.y + TITLE_BAR_H + 1 }
    fn content_w(&self) -> u16 { self.w.saturating_sub(2) }
    fn content_h(&self) -> u16 { self.h.saturating_sub(TITLE_BAR_H + 2) }
}

struct WinManager {
    wins: [Option<Window>; MAX_WINDOWS],
    count: u8,
}

impl WinManager {
    const fn new() -> Self {
        Self { wins: [None,None,None,None,None,None,None,None], count: 0 }
    }

    fn create(&mut self, x:u16, y:u16, w:u16, h:u16,
              pid:u64, title:&[u8]) -> Option<u8> {
        for slot in 0..MAX_WINDOWS {
            if self.wins[slot].is_none() {
                let id = self.count;
                self.count = self.count.wrapping_add(1);
                let color = WIN_COLORS[slot % 8];
                let mut tbuf = [0u8; 48];
                let tlen = title.len().min(47);
                tbuf[..tlen].copy_from_slice(&title[..tlen]);
                self.wins[slot] = Some(Window {
                    x,y,w,h, owner_pid:pid,
                    color, title:tbuf, title_len:tlen as u8,
                });
                return Some(id);
            }
        }
        None
    }

    fn find_by_pid(&mut self, pid:u64) -> Option<&mut Window> {
        for s in self.wins.iter_mut() {
            if let Some(w) = s { if w.owner_pid == pid { return Some(w); } }
        }
        None
    }

    fn close_by_pid(&mut self, pid:u64) {
        for s in self.wins.iter_mut() {
            if s.as_ref().map(|w| w.owner_pid==pid).unwrap_or(false) { *s=None; }
        }
    }
}

#[no_mangle]
pub extern "C" fn _start() -> ! {
    // ⑦ تسجيل مع init (legacy) + Name Server
    let mut reg = [0u8; MSG_SIZE];
    reg[0] = MSG_REGISTER;
    reg[2..18].copy_from_slice(b"display\0\0\0\0\0\0\0\0\0");
    sys::send(0, &reg);
    sys::ns_register(b"display_server", 0);
    sys::print("[display] registered with Name Server\n");

    // جلب FB
    let mut fb = FbInfo::zeroed();
    let has_fb = sys::get_fb_info(&mut fb);

    // Phase 36: تعيين FB مباشرة في فضاء المستخدم (Zero-Copy)
    if has_fb && fb.width > 0 {
        let fb_ptr = sys::map_framebuffer(FB_VIRT_HINT);
        unsafe {
            G_FB_PTR   = fb_ptr;
            G_PITCH_PX = if fb.pitch > 0 { fb.pitch as usize / 4 } else { fb.width as usize };
        }
        if fb_ptr.is_null() {
            sys::print("[display] Zero-Copy FB: map FAILED, fallback to syscalls\n");
        } else {
            sys::print("[display] Zero-Copy FB: mapped OK — direct VRAM writes active\n");
        }
    }

    if has_fb && fb.width > 0 {
        draw_desktop(&fb);
    } else {
        vga::clear(COLOR_BLACK);
        vga::print_at(0,0,b"Tamra display_server (VGA fallback)",COLOR_LGREEN,COLOR_BLACK);
    }

    let mut wm  = WinManager::new();
    let mut buf = [0u8; MSG_SIZE];

    loop {
        if sys::recv(&mut buf).is_err() { sys::yield_now(); continue; }
        let pid  = sys::get_sender();
        let kind = buf[0];

        let reply: [u8; MSG_SIZE] = match kind {

            DISP_PRINT => {
                let req = DisplayMsg { raw: buf };
                if has_fb && fb.width > 0 {
                    let x = req.col() as usize * 8;
                    let y = req.row() as usize * 16 + 20;
                    let fg = vga_rgb(req.fg()); let bg = vga_rgb(req.bg());
                    for (i,&b) in req.text().iter().enumerate() {
                        if b==0 { break; }
                        sys::draw_char_fb(b, x+i*8, y, fg, bg);
                    }
                } else {
                    vga::print_at(req.col(),req.row(),req.text(),req.fg(),req.bg());
                }
                mk_ack()
            }

            DISP_CLEAR => {
                let req = DisplayMsg { raw: buf };
                if has_fb && fb.width > 0 {
                    let c = vga_rgb(req.bg());
                    fill_rect(0,20,fb.width as u16,(fb.height as u16).saturating_sub(20),c.0,c.1,c.2);
                } else { vga::clear(req.bg()); }
                mk_ack()
            }

            // ── Phase 5 Window Compositor ──────────────────────────

            DISP_WIN_CREATE => {
                // [0x10][flags][x_lo][x_hi][y_lo][y_hi][w_lo][w_hi][h_lo][h_hi][title..]
                let wx = u16::from_le_bytes([buf[2],buf[3]]);
                let wy = u16::from_le_bytes([buf[4],buf[5]]);
                let ww = u16::from_le_bytes([buf[6],buf[7]]);
                let wh = u16::from_le_bytes([buf[8],buf[9]]);
                let te = buf[10..].iter().position(|&b|b==0).unwrap_or(246);
                let title = &buf[10..10+te];
                let mut r = [0u8; MSG_SIZE];
                if has_fb && fb.width > 0 {
                    match wm.create(wx,wy,ww,wh,pid,title) {
                        Some(wid) => {
                            if let Some(w) = wm.find_by_pid(pid) { draw_window(w); }
                            r[0]=DISP_WIN_CREATED; r[1]=wid;
                        }
                        None => { r[0]=DISP_WIN_ERR; r[1]=0xFF; }
                    }
                } else { r[0]=DISP_WIN_ERR; r[1]=0xFE; }
                r
            }

            DISP_WIN_CLOSE => {
                wm.close_by_pid(pid);
                if has_fb && fb.width > 0 {
                    draw_desktop(&fb);
                    for s in wm.wins.iter_mut() {
                        if let Some(w) = s { draw_window(w); }
                    }
                }
                mk_ok()
            }

            DISP_WIN_FILL => {
                // [0x12][wid][rx_lo][rx_hi][ry_lo][ry_hi][rw_lo][rw_hi][rh_lo][rh_hi][R][G][B]
                if has_fb {
                    let rx=u16::from_le_bytes([buf[2],buf[3]]);
                    let ry=u16::from_le_bytes([buf[4],buf[5]]);
                    let rw=u16::from_le_bytes([buf[6],buf[7]]);
                    let rh=u16::from_le_bytes([buf[8],buf[9]]);
                    let (r,g,b)=(buf[10],buf[11],buf[12]);
                    if let Some(w) = wm.find_by_pid(pid) {
                        let ax = w.content_x().saturating_add(rx);
                        let ay = w.content_y().saturating_add(ry);
                        let fw = rw.min(w.content_w().saturating_sub(rx));
                        let fh = rh.min(w.content_h().saturating_sub(ry));
                        fill_rect(ax,ay,fw,fh,r,g,b);
                    }
                }
                mk_ok()
            }

            DISP_WIN_TEXT => {
                // [0x13][wid][rx_lo][rx_hi][ry_lo][ry_hi][R][G][B][BR][BG][BB][text..]
                if has_fb {
                    let rx=u16::from_le_bytes([buf[2],buf[3]]) as usize;
                    let ry=u16::from_le_bytes([buf[4],buf[5]]) as usize;
                    let fg=(buf[6],buf[7],buf[8]);
                    let bg=(buf[9],buf[10],buf[11]);
                    if let Some(w) = wm.find_by_pid(pid) {
                        let bx=w.content_x() as usize+rx;
                        let by=w.content_y() as usize+ry;
                        for (i,&ch) in buf[12..].iter().enumerate() {
                            if ch==0 { break; }
                            sys::draw_char_fb(ch,bx+i*8,by,fg,bg);
                        }
                    }
                }
                mk_ok()
            }

            DISP_WIN_TITLE => {
                // [0x14][wid][new title..]
                if has_fb {
                    if let Some(w) = wm.find_by_pid(pid) {
                        let tl=buf[2..].iter().position(|&b|b==0).unwrap_or(254).min(47);
                        w.title[..tl].copy_from_slice(&buf[2..2+tl]);
                        w.title_len=tl as u8;
                        draw_titlebar(w);
                    }
                }
                mk_ok()
            }

            _ => mk_nak(),
        };

        if let Some(port) = pid_to_port(pid) { sys::send(port, &reply); }
    }
}

fn draw_demo_windows(fb: &FbInfo) {
    // نافذة 1: Terminal
    let w1 = Window {
        x: 30, y: 40, w: 300, h: 200,
        owner_pid: 99,
        color: WIN_COLORS[0],
        title: {let mut t=[0u8;48]; let s=b"Terminal"; t[..s.len()].copy_from_slice(s); t},
        title_len: 8,
    };
    draw_window(&w1);
    // محتوى: نص بداخل النافذة
    let lines: &[&[u8]] = &[
        b"Tamra OS v0.5 - Phase 5",
        b"> compositor running",
        b"> windows: ACTIVE",
        b"_",
    ];
    for (i, line) in lines.iter().enumerate() {
        let bx = w1.content_x() as usize + 4;
        let by = w1.content_y() as usize + 4 + i * 14;
        for (j, &ch) in line.iter().enumerate() {
            sys::draw_char_fb(ch, bx + j*8, by, (0xAA,0xFF,0xAA), WIN_BODY);
        }
    }

    // نافذة 2: System Info
    let w2 = Window {
        x: 360, y: 60, w: 380, h: 160,
        owner_pid: 98,
        color: WIN_COLORS[1],
        title: {let mut t=[0u8;48]; let s=b"System Info"; t[..s.len()].copy_from_slice(s); t},
        title_len: 11,
    };
    draw_window(&w2);
    let info: &[&[u8]] = &[
        b"CPU:  x86_64  KVM accelerated",
        b"RAM:  256 MB",
        b"FB:   800x600 bpp=24",
        b"WM:   Tamra Compositor v1.0",
    ];
    for (i, line) in info.iter().enumerate() {
        let bx = w2.content_x() as usize + 4;
        let by = w2.content_y() as usize + 4 + i * 14;
        for (j, &ch) in line.iter().enumerate() {
            sys::draw_char_fb(ch, bx + j*8, by, (0xFF,0xE0,0x60), WIN_BODY);
        }
    }

    // نافذة 3: About Tamra
    let w3 = Window {
        x: 80, y: 280, w: 260, h: 140,
        owner_pid: 97,
        color: WIN_COLORS[4],
        title: {let mut t=[0u8;48]; let s=b"About Tamra"; t[..s.len()].copy_from_slice(s); t},
        title_len: 11,
    };
    draw_window(&w3);
    let about: &[&[u8]] = &[
        b"Tamra Microkernel OS",
        b"Phase 5: Compositor",
        b"(c) 2026 Ameen",
    ];
    for (i, line) in about.iter().enumerate() {
        let bx = w3.content_x() as usize + 4;
        let by = w3.content_y() as usize + 8 + i * 16;
        for (j, &ch) in line.iter().enumerate() {
            sys::draw_char_fb(ch, bx + j*8, by, TEXT_WHITE, WIN_BODY);
        }
    }
    let _ = fb;
}

fn draw_desktop(fb: &FbInfo) {
    let (w,h) = (fb.width as u16, fb.height as u16);
    // Phase 6: سريع — فقط خلفية + Taskbar بدون رسم نص
    fill_rect(0,0,w,h,DESK_BG.0,DESK_BG.1,DESK_BG.2);
    fill_rect(0,0,w,20,TASKBAR_BG.0,TASKBAR_BG.1,TASKBAR_BG.2);
    // Taskbar label — نص قصير فقط
    let title = b"Tamra OS | P6";
    for (i,&b) in title.iter().enumerate() {
        sys::draw_char_fb(b,4+i*8,2,TEXT_WHITE,TASKBAR_BG);
    }
}

fn draw_window(w: &Window) {
    let (r,g,b) = w.color;
    // إطار
    fill_rect(w.x,w.y,w.w,w.h,WIN_BORDER_C.0,WIN_BORDER_C.1,WIN_BORDER_C.2);
    // title bar
    draw_titlebar(w);
    // محتوى
    fill_rect(w.content_x(),w.content_y(),w.content_w(),w.content_h(),
        WIN_BODY.0,WIN_BODY.1,WIN_BODY.2);
    // زر إغلاق
    let cx=w.x+w.w.saturating_sub(14);
    let cy=w.y+3;
    fill_rect(cx,cy,12,12,0xCC,0x22,0x22);
    sys::draw_char_fb(b'x',cx as usize+2,cy as usize+2,TEXT_WHITE,(0xCC,0x22,0x22));
    let _ = (r,g,b);
}

fn draw_titlebar(w: &Window) {
    let (r,g,b)=w.color;
    fill_rect(w.x+1,w.y+1,w.w.saturating_sub(2),TITLE_BAR_H-1,r,g,b);
    let tx=w.x as usize+6; let ty=w.y as usize+3;
    let max_x=(w.x+w.w.saturating_sub(20)) as usize;
    for (i,&ch) in w.title[..w.title_len as usize].iter().enumerate() {
        if tx+i*8+8>max_x { break; }
        sys::draw_char_fb(ch,tx+i*8,ty,TEXT_WHITE,(r,g,b));
    }
}

fn mk_ack() -> [u8;MSG_SIZE] { let mut m=[0u8;MSG_SIZE]; m[0]=DISP_ACK; m }
fn mk_ok()  -> [u8;MSG_SIZE] { let mut m=[0u8;MSG_SIZE]; m[0]=DISP_WIN_OK; m }
fn mk_nak() -> [u8;MSG_SIZE] { let mut m=[0u8;MSG_SIZE]; m[0]=DISP_NAK; m }

fn vga_rgb(c:u8) -> (u8,u8,u8) {
    const P:[(u8,u8,u8);16]=[(0,0,0),(0,0,170),(0,170,0),(0,170,170),
        (170,0,0),(170,0,170),(170,85,0),(170,170,170),(85,85,85),
        (85,85,255),(85,255,85),(85,255,255),(255,85,85),(255,85,255),
        (255,255,85),(255,255,255)];
    P[(c&0xF) as usize]
}

fn pid_to_port(pid:u64) -> Option<usize> {
    if pid==1 { Some(0) } else { None }
}

#[panic_handler]
fn panic(_:&core::panic::PanicInfo) -> ! {
    sys::print("[disp] PANIC\n");
    loop { sys::yield_now(); }
}
