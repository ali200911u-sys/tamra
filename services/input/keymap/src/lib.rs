// SPDX-License-Identifier: LicenseRef-Custom
// Copyright (c) 2026 Qtoom & Ameen. All rights reserved.

//! # input_keymap — مفكك لوحة المفاتيح وخرائط الرموز النقي لنظام «تمرة»
//!
//! حزمة `no_std` خالصة (`0 unsafe`, `0 syscalls`).

#![no_std]

pub mod scancode;
pub mod us;

pub use scancode::{KeyEvent, ScancodeDecoder};
pub use us::{apply_modifiers, map_us_set1_char};

#[cfg(test)]
mod tests {
    use super::*;
    use tamra_proto::input::{INPUT_MOD_CAPS, INPUT_MOD_SHIFT};

    #[test]
    fn shift_caps_and_break_codes() {
        let mut dec = ScancodeDecoder::new();
        // 'a' unshifted
        let e1 = dec.feed(0x1E).unwrap();
        assert!(e1.pressed && e1.ch == b'a' && e1.modifiers == 0);
        // release 'a'
        let e2 = dec.feed(0x9E).unwrap();
        assert!(!e2.pressed && e2.ch == 0);

        // hold Left Shift + press 'a' -> 'A', press '1' -> '!'
        assert_eq!(dec.feed(0x2A).unwrap().modifiers, INPUT_MOD_SHIFT);
        assert_eq!(dec.feed(0x1E).unwrap().ch, b'A');
        assert_eq!(dec.feed(0x02).unwrap().ch, b'!');

        // CapsLock + Shift cancels alpha shift back to lowercase 'a', keeps '1' as '!'
        let caps = dec.feed(0x3A).unwrap();
        assert_eq!(caps.modifiers, INPUT_MOD_SHIFT | INPUT_MOD_CAPS);
        assert_eq!(dec.feed(0x1E).unwrap().ch, b'a');
        assert_eq!(dec.feed(0x02).unwrap().ch, b'!');

        // Release Shift -> CapsLock keeps alpha uppercase 'A', digit '1'
        let _ = dec.feed(0xAA);
        assert_eq!(dec.feed(0x1E).unwrap().ch, b'A');
        assert_eq!(dec.feed(0x02).unwrap().ch, b'1');
    }

    #[test]
    fn extended_prefix_and_pause_sequence() {
        let mut dec = ScancodeDecoder::new();
        // Extended Up Arrow (0xE0 0x48)
        assert_eq!(dec.feed(0xE0), None);
        let up = dec.feed(0x48).unwrap();
        assert!(up.extended && up.pressed && up.keycode == 0xE048 && up.ch == 0);

        // Pause sequence (6 bytes total) yields no spurious events.
        for b in [0xE1u8, 0x1D, 0x45, 0xE1, 0x9D, 0xC5] {
            assert_eq!(dec.feed(b), None);
        }
        // Next normal key works cleanly.
        assert_eq!(dec.feed(0x10).unwrap().ch, b'q');
    }
}
