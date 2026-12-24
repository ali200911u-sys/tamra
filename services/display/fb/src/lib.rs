// SPDX-License-Identifier: LicenseRef-Custom
// Copyright (c) 2026 Qtoom & Ameen. All rights reserved.

//! # display_fb — حزمة إدارة المخزن الخلفي وصيغ البكسلات والقصّ لخادم `display`
//!
//! حزمة `no_std` نقية تماماً (`0 unsafe`, `0 syscalls`).

#![no_std]

pub mod backbuffer;
pub mod format;
pub mod rect;

pub use backbuffer::{Backbuffer, FramebufferSink, MemorySink};
pub use format::{PixelFormat, PixelLayout};
pub use rect::{DirtyTracker, Rect};

#[cfg(test)]
mod tests {
    use super::*;
    use qet4_abi::syscall::FbInfo;

    #[test]
    fn rect_clip_intersect_and_union() {
        let a = Rect::new(-10, 5, 30, 20);
        let clamped = a.clamp_screen(100, 100);
        assert_eq!(clamped, Rect::new(0, 5, 20, 20));

        let b = Rect::new(15, 10, 10, 15);
        assert_eq!(clamped.intersect(&b), Rect::new(15, 10, 5, 15));

        let mut dt = DirtyTracker::new();
        dt.mark(Rect::new(10, 20, 5, 5));
        dt.mark(Rect::new(30, 40, 10, 10));
        assert_eq!(dt.take_clamped(25, 45), Some(Rect::new(10, 20, 15, 25)));
        assert_eq!(dt.take_clamped(25, 45), None);
    }

    #[test]
    fn format_conversion_and_dirty_present() {
        // Test RGBX32 (`r=0, g=8, b=16`) conversion from ARGB8888 (`0xFF_11_22_33`).
        let fb = FbInfo {
            width: 8,
            height: 6,
            pitch: 32,
            fmt: 4 | (0 << 8) | (8 << 16) | (16 << 24),
            phys_lo: 0,
            phys_hi: 0,
        };
        let pfmt = PixelFormat::from_fb(&fb).unwrap();
        assert_eq!(pfmt.layout, PixelLayout::Rgbx32);

        let mut bb = Backbuffer::new(8, 6).unwrap();
        bb.pixels_mut()[2 * 8 + 3] = 0xFF_11_22_33;

        let mut sink = MemorySink::new(8, 6, pfmt);
        let blitted = bb.present_rect(&mut sink, Rect::new(3, 2, 1, 1));
        assert_eq!(blitted, 1);

        let off = 2 * 32 + 3 * 4;
        assert_eq!(&sink.raw[off..off + 4], &[0x11, 0x22, 0x33, 0x00]);
    }
}
