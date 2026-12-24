// SPDX-License-Identifier: LicenseRef-Custom
// Copyright (c) 2026 Qtoom & Ameen. All rights reserved.

//! # display_gfx — محرك الرسم ثنائي الأبعاد والخطوط النقي لنظام «تمرة»
//!
//! حزمة `no_std` نقية (`0 unsafe`, `0 syscalls`).

#![no_std]

pub mod canvas;
pub mod cursor;
pub mod font;

pub use canvas::{Canvas, blend_argb, lerp_rgb};
pub use cursor::{CURSOR_H, CURSOR_W, draw_cursor};
pub use font::{CHAR_H, CHAR_W};

#[cfg(test)]
mod tests {
    use super::*;
    use display_fb::{Backbuffer, Rect};

    #[test]
    fn canvas_clips_and_draws_glyph_and_blends() {
        let mut bb = Backbuffer::new(32, 32).unwrap();
        let mut c = Canvas::new(bb.pixels_mut(), 32, 32, 32)
            .unwrap()
            .with_clip(Rect::new(4, 4, 24, 24));
        c.fill_rect(Rect::new(0, 0, 32, 32), 0xFF_10_20_30);
        // Outside clip must stay untouched (0).
        assert_eq!(bb.pixels()[0], 0);
        // Inside clip gets filled cleanly.
        assert_eq!(bb.pixels()[4 * 32 + 4], 0xFF_10_20_30);

        let mut c2 = Canvas::new(bb.pixels_mut(), 32, 32, 32).unwrap();
        c2.fill_rect_alpha(Rect::new(4, 4, 4, 4), 0x80_FF_FF_FF);
        c2.draw_str(8, 8, b"Tamra", 0xFF_FF_FF_FF, None);

        assert_ne!(bb.pixels()[4 * 32 + 4], 0xFF_10_20_30);
        let lit = (8..24)
            .flat_map(|y| (8..16).map(move |x| (x, y)))
            .any(|(x, y)| bb.pixels()[y * 32 + x] == 0xFF_FF_FF_FF);
        assert!(lit, "glyph pixels must be lit");
    }
}
