#[allow(dead_code)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Color {
    Black = 0, Blue = 1, Green = 2, Cyan = 3, Red = 4, Magenta = 5,
    Brown = 6, LightGray = 7, DarkGray = 8, LightBlue = 9,
    LightGreen = 10, LightCyan = 11, LightRed = 12, Pink = 13,
    Yellow = 14, White = 15,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
struct VgaChar { ascii: u8, color: u8 }

#[repr(transparent)]
struct Buffer { chars: [[VgaChar; 80]; 25] }

pub struct Writer {
    col: usize, row: usize, fg: Color, bg: Color,
}

impl Writer {
    fn buffer(&mut self) -> &'static mut Buffer {
        unsafe { &mut *(0xb8000 as *mut Buffer) }
    }

    pub fn write_byte(&mut self, byte: u8) {
        match byte {
            b'\n' => self.new_line(),
            b'\r' => self.col = 0,
            byte => {
                if self.col >= 80 { self.new_line(); }
                let row = self.row; let col = self.col;
                let color = (self.bg as u8) << 4 | (self.fg as u8);
                let buffer = self.buffer();
                unsafe {
                    core::ptr::write_volatile(&mut buffer.chars[row][col], VgaChar { ascii: byte, color });
                }
                self.col += 1;
            }
        }
    }

    pub fn write_str(&mut self, s: &str) {
        for byte in s.bytes() {
            match byte {
                0x20..=0x7e | b'\n' | b'\r' => self.write_byte(byte),
                _ => self.write_byte(0xfe),
            }
        }
    }

    fn new_line(&mut self) {
        if self.row < 24 { self.row += 1; } else {
            let buffer = self.buffer();
            for row in 0..24 {
                for col in 0..80 {
                    unsafe {
                        let ch = core::ptr::read_volatile(&buffer.chars[row + 1][col]);
                        core::ptr::write_volatile(&mut buffer.chars[row][col], ch);
                    }
                }
            }
            self.clear_row(24);
        }
        self.col = 0;
    }

    fn clear_row(&mut self, row: usize) {
        let blank = VgaChar { ascii: b' ', color: (self.bg as u8) << 4 | (self.fg as u8) };
        let buffer = self.buffer();
        for col in 0..80 {
            unsafe { core::ptr::write_volatile(&mut buffer.chars[row][col], blank); }
        }
    }

    pub fn clear(&mut self) {
        for row in 0..25 { self.clear_row(row); }
        self.row = 0; self.col = 0;
    }

    pub fn write_colored_raw(&mut self, s: &str, fg: Color, bg: Color) {
        let old_fg = self.fg; let old_bg = self.bg;
        self.fg = fg; self.bg = bg;
        self.write_str(s);
        self.fg = old_fg; self.bg = old_bg;
    }
}

pub static WRITER: spin::Mutex<Writer> = spin::Mutex::new(Writer {
    col: 0, row: 0, fg: Color::LightGray, bg: Color::Black,
});
