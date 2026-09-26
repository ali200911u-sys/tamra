use crate::hal::{TextOutput, Color as HalColor};
use crate::drivers::vga;

pub struct VgaTextOutput;

impl TextOutput for VgaTextOutput {
    fn write_str(&mut self, s: &str) {
        vga::WRITER.lock().write_str(s);
    }
    fn write_colored(&mut self, s: &str, fg: HalColor, bg: HalColor) {
        vga::WRITER.lock().write_colored_raw(s, map_color(fg), map_color(bg));
    }
    fn clear(&mut self) {
        vga::WRITER.lock().clear();
    }
}

fn map_color(c: HalColor) -> vga::Color {
    match c {
        HalColor::Black => vga::Color::Black,
        HalColor::Red => vga::Color::Red,
        HalColor::Green => vga::Color::Green,
        HalColor::Yellow => vga::Color::Brown,
        HalColor::Blue => vga::Color::Blue,
        HalColor::Magenta => vga::Color::Magenta,
        HalColor::Cyan => vga::Color::Cyan,
        HalColor::White => vga::Color::White,
        HalColor::DarkGray => vga::Color::DarkGray,
        HalColor::LightRed => vga::Color::LightRed,
        HalColor::LightGreen => vga::Color::LightGreen,
        HalColor::LightYellow => vga::Color::Yellow,
        HalColor::LightBlue => vga::Color::LightBlue,
        HalColor::LightMagenta => vga::Color::Pink,
        HalColor::LightCyan => vga::Color::LightCyan,
        HalColor::LightGray => vga::Color::LightGray,
    }
}
