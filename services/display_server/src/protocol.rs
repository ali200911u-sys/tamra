// ══════════════════════════════════════════════════════════════
// display_server/src/protocol.rs
// بروتوكول IPC بين init/clients وdisplay_server
// ══════════════════════════════════════════════════════════════

pub const MSG_SIZE: usize = 256;

// ── ثوابت بروتوكول التسجيل مع init ─────────────────────────
// مكرّرة هنا (نفس نمط vfs_server) — القيم تتطابق مع init/src/protocol.rs
// TODO Phase 5+: نقل لـ `qet4_ipc` crate مشترك يقضي على التكرار كلياً
#[allow(dead_code)] pub const MSG_REGISTER: u8 = 0x01;
#[allow(dead_code)] pub const MSG_ACK:      u8 = 0xFF;
#[allow(dead_code)] pub const MSG_NAK:      u8 = 0xFE;

// ── أوامر display_server ─────────────────────────────────────
/// طباعة نص عند (col, row) بالألوان المحددة
pub const DISP_PRINT:  u8 = 0x01;
/// مسح الشاشة كاملاً بلون خلفية محدد
pub const DISP_CLEAR:  u8 = 0x02;
/// تمرير الشاشة سطراً واحداً للأعلى (Phase 5)
pub const DISP_SCROLL: u8 = 0x03;
/// تأكيد تنفيذ الطلب
pub const DISP_ACK:    u8 = 0xFF;
/// رفض الطلب (حدود خارج النطاق أو opcode مجهول)
pub const DISP_NAK:    u8 = 0xFE;

// ── ألوان VGA (16 لون) ──────────────────────────────────────
pub const COLOR_BLACK:    u8 = 0;
pub const COLOR_BLUE:     u8 = 1;
pub const COLOR_GREEN:    u8 = 2;
pub const COLOR_CYAN:     u8 = 3;
pub const COLOR_RED:      u8 = 4;
pub const COLOR_MAGENTA:  u8 = 5;
pub const COLOR_BROWN:    u8 = 6;
pub const COLOR_LGRAY:    u8 = 7;
pub const COLOR_DGRAY:    u8 = 8;
pub const COLOR_LBLUE:    u8 = 9;
pub const COLOR_LGREEN:   u8 = 10;
pub const COLOR_LCYAN:    u8 = 11;
pub const COLOR_LRED:     u8 = 12;
pub const COLOR_LMAGENTA: u8 = 13;
pub const COLOR_YELLOW:   u8 = 14;
pub const COLOR_WHITE:    u8 = 15;

// ── تخطيط DisplayMsg (256 بايت ثابت) ───────────────────────
// [0]      kind      — نوع الطلب (DISP_*)
// [1]      col       — العمود (0..79)
// [2]      row       — الصف (0..24)
// [3]      fg_color  — لون النص (0..15)
// [4]      bg_color  — لون الخلفية (0..15)
// [5..136] text      — نص ASCII (حتى 131 بايت + null terminator)
// [136..255] reserved
#[repr(C)]
pub struct DisplayMsg {
    pub raw: [u8; MSG_SIZE],
}

impl DisplayMsg {
    pub fn kind(&self)  -> u8  { self.raw[0] }
    pub fn col(&self)   -> u8  { self.raw[1] }
    pub fn row(&self)   -> u8  { self.raw[2] }
    pub fn fg(&self)    -> u8  { self.raw[3] }
    pub fn bg(&self)    -> u8  { self.raw[4] }

    /// يُعيد شريحة النص حتى أول null أو نهاية الحقل (131 بايت)
    pub fn text(&self) -> &[u8] {
        let end = self.raw[5..136]
            .iter()
            .position(|&b| b == 0)
            .unwrap_or(131);
        &self.raw[5..5 + end]
    }

    pub fn reply_ack() -> Self {
        let mut m = [0u8; MSG_SIZE];
        m[0] = DISP_ACK;
        DisplayMsg { raw: m }
    }

    pub fn reply_nak() -> Self {
        let mut m = [0u8; MSG_SIZE];
        m[0] = DISP_NAK;
        DisplayMsg { raw: m }
    }
}

// ══════════════════════════════════════════════════════════════
// Phase 5 — Window Compositor Protocol
// ══════════════════════════════════════════════════════════════

/// إنشاء نافذة جديدة
/// [0x10][flags][x_lo][x_hi][y_lo][y_hi][w_lo][w_hi][h_lo][h_hi][title(up to 246)]
pub const DISP_WIN_CREATE: u8 = 0x10;

/// إغلاق نافذة
/// [0x11][wid]
pub const DISP_WIN_CLOSE:  u8 = 0x11;

/// تعبئة مستطيل داخل النافذة بلون صلب
/// [0x12][wid][x_lo][x_hi][y_lo][y_hi][w_lo][w_hi][h_lo][h_hi][r][g][b]
pub const DISP_WIN_FILL:   u8 = 0x12;

/// كتابة سطر نص داخل النافذة
/// [0x13][wid][x_lo][x_hi][y_lo][y_hi][r][g][b][br][bg][bb][text(up to 244)]
pub const DISP_WIN_TEXT:   u8 = 0x13;

/// تحديث عنوان شريط النافذة
/// [0x14][wid][text(up to 254)]
pub const DISP_WIN_TITLE:  u8 = 0x14;

/// رد: نافذة أُنشئت بنجاح — [0xF0][wid]
pub const DISP_WIN_CREATED: u8 = 0xF0;
/// رد: خطأ — [0xF1][err_code]
pub const DISP_WIN_ERR:    u8 = 0xF1;
/// رد: تمّ — [0xF2]
pub const DISP_WIN_OK:     u8 = 0xF2;

// ── ثوابت الـ Compositor ─────────────────────────────────────
pub const MAX_WINDOWS:    usize = 8;
pub const TITLE_BAR_H:    u16   = 18;
pub const WIN_BORDER:     u16   = 1;

// ── ألوان ثابتة للنوافذ ──────────────────────────────────────
pub const WIN_COLORS: [(u8,u8,u8); 8] = [
    (0x20, 0x60, 0xC0),  // أزرق  — window 0
    (0x20, 0x90, 0x40),  // أخضر  — window 1
    (0x90, 0x30, 0x20),  // أحمر  — window 2
    (0x70, 0x20, 0x90),  // بنفسجي
    (0x10, 0x80, 0x90),  // سماوي
    (0x90, 0x70, 0x10),  // ذهبي
    (0x90, 0x30, 0x60),  // وردي
    (0x30, 0x60, 0x30),  // زيتي
];
