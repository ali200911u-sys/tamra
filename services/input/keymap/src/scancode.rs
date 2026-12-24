// SPDX-License-Identifier: LicenseRef-Custom
// Copyright (c) 2026 Qtoom & Ameen. All rights reserved.

//! آلة حالة فك شفرات `Scancode Set 1` وتتبّع المفاتيح المعدّلة (`0 unsafe`).

use tamra_proto::input::{INPUT_MOD_ALT, INPUT_MOD_CAPS, INPUT_MOD_CTRL, INPUT_MOD_SHIFT};

use crate::us::{apply_modifiers, map_us_set1_char};

/// حدث مفتاح نقي ناتج عن مفكك `Scancode Set 1`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KeyEvent {
    /// رمز المفتاح: `0x00xx` للقياسي، `0xE0xx` للممتد (مثل الأسهم/Delete).
    pub keycode: u16,
    pub pressed: bool,
    pub extended: bool,
    pub ch: u8,
    pub modifiers: u16,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct ScancodeDecoder {
    extended: bool,
    pause_skip: u8,
    lshift: bool,
    rshift: bool,
    lctrl: bool,
    rctrl: bool,
    lalt: bool,
    ralt: bool,
    caps_lock: bool,
}

impl ScancodeDecoder {
    pub const fn new() -> Self {
        Self {
            extended: false,
            pause_skip: 0,
            lshift: false,
            rshift: false,
            lctrl: false,
            rctrl: false,
            lalt: false,
            ralt: false,
            caps_lock: false,
        }
    }

    pub const fn modifiers(&self) -> u16 {
        let mut m = 0u16;
        if self.lshift || self.rshift {
            m |= INPUT_MOD_SHIFT;
        }
        if self.lctrl || self.rctrl {
            m |= INPUT_MOD_CTRL;
        }
        if self.lalt || self.ralt {
            m |= INPUT_MOD_ALT;
        }
        if self.caps_lock {
            m |= INPUT_MOD_CAPS;
        }
        m
    }

    pub fn feed(&mut self, byte: u8) -> Option<KeyEvent> {
        if self.pause_skip > 0 {
            self.pause_skip -= 1;
            return None;
        }
        if byte == 0xE1 {
            // Pause/Break emits 6 bytes (0xE1 1D 45 E1 9D C5); skip cleanly.
            self.pause_skip = 5;
            return None;
        }
        if byte == 0xE0 {
            self.extended = true;
            return None;
        }

        let ext = self.extended;
        self.extended = false;
        let pressed = (byte & 0x80) == 0;
        let raw = byte & 0x7F;
        let keycode = if ext {
            0xE000u16 | (raw as u16)
        } else {
            raw as u16
        };

        self.update_modifier(raw, ext, pressed);
        let modifiers = self.modifiers();
        let ch = if pressed && !ext {
            let (u, s) = map_us_set1_char(raw);
            if u == 0 {
                0
            } else {
                apply_modifiers(u, s, (modifiers & INPUT_MOD_SHIFT) != 0, self.caps_lock)
            }
        } else if pressed && ext && raw == 0x1C {
            b'\n' // Numpad Enter
        } else if pressed && ext && raw == 0x35 {
            b'/' // Numpad Slash
        } else {
            0
        };

        Some(KeyEvent {
            keycode,
            pressed,
            extended: ext,
            ch,
            modifiers,
        })
    }

    fn update_modifier(&mut self, raw: u8, ext: bool, pressed: bool) {
        match (ext, raw) {
            (false, 0x2A) => self.lshift = pressed,
            (false, 0x36) => self.rshift = pressed,
            (false, 0x1D) => self.lctrl = pressed,
            (true, 0x1D) => self.rctrl = pressed,
            (false, 0x38) => self.lalt = pressed,
            (true, 0x38) => self.ralt = pressed,
            (false, 0x3A) if pressed => self.caps_lock = !self.caps_lock,
            _ => {}
        }
    }
}
