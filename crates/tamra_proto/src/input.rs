// SPDX-License-Identifier: LicenseRef-Custom
// Copyright (c) 2026 Qtoom & Ameen. All rights reserved.

//! عقد أحداث الإدخال (لوحة المفاتيح والفأرة) بين خدمة `input` وبقية خدمات نظام «تمرة».

use crate::MsgHeader;

pub const INPUT_OP_SUBSCRIBE: u16 = 0x401;
pub const INPUT_OP_POLL_EVENT: u16 = 0x402;
pub const INPUT_OP_SET_POINTER_BOUNDS: u16 = 0x403;
pub const INPUT_OP_EVENT: u16 = 0x404;

/// أنواع أحداث الإدخال (`InputEventMsg::event_kind`)
pub const INPUT_KIND_NONE: u16 = 0;
pub const INPUT_KIND_KEY_DOWN: u16 = 1;
pub const INPUT_KIND_KEY_UP: u16 = 2;
pub const INPUT_KIND_MOUSE_MOVE: u16 = 3;
pub const INPUT_KIND_MOUSE_BUTTON: u16 = 4;

/// أقنعة المفاتيح المعدّلة (`InputEventMsg::modifiers`)
pub const INPUT_MOD_SHIFT: u16 = 1 << 0;
pub const INPUT_MOD_CTRL: u16 = 1 << 1;
pub const INPUT_MOD_ALT: u16 = 1 << 2;
pub const INPUT_MOD_CAPS: u16 = 1 << 3;

/// أقنعة أزرار الفأرة (`InputEventMsg::code_or_buttons`)
pub const MOUSE_BTN_LEFT: u32 = 1 << 0;
pub const MOUSE_BTN_RIGHT: u32 = 1 << 1;
pub const MOUSE_BTN_MIDDLE: u32 = 1 << 2;

/// أعلام إضافية داخل `InputEventMsg::y_or_flags` لأحداث المفاتيح
pub const INPUT_FLAG_EXTENDED: i32 = 1 << 0;

/// حدث إدخال موحّد (مفاتيح أو فأرة) بحجم ثابت (`32` بايت)
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InputEventMsg {
    pub hdr: MsgHeader,
    pub event_kind: u16,
    pub modifiers: u16,
    pub code_or_buttons: u32,
    pub x_or_ch: i32,
    pub y_or_flags: i32,
}

impl InputEventMsg {
    pub const fn empty(op: u16, status: i64) -> Self {
        Self {
            hdr: MsgHeader::new(op, status),
            event_kind: INPUT_KIND_NONE,
            modifiers: 0,
            code_or_buttons: 0,
            x_or_ch: 0,
            y_or_flags: 0,
        }
    }

    pub const fn key(
        pressed: bool,
        keycode: u16,
        ch: u8,
        modifiers: u16,
        extended: bool,
    ) -> Self {
        Self {
            hdr: MsgHeader::new(INPUT_OP_EVENT, 0),
            event_kind: if pressed {
                INPUT_KIND_KEY_DOWN
            } else {
                INPUT_KIND_KEY_UP
            },
            modifiers,
            code_or_buttons: keycode as u32,
            x_or_ch: ch as i32,
            y_or_flags: if extended { INPUT_FLAG_EXTENDED } else { 0 },
        }
    }

    pub const fn mouse_move(x: i32, y: i32, buttons: u8) -> Self {
        Self {
            hdr: MsgHeader::new(INPUT_OP_EVENT, 0),
            event_kind: INPUT_KIND_MOUSE_MOVE,
            modifiers: 0,
            code_or_buttons: buttons as u32,
            x_or_ch: x,
            y_or_flags: y,
        }
    }

    pub const fn mouse_button(x: i32, y: i32, buttons: u8) -> Self {
        Self {
            hdr: MsgHeader::new(INPUT_OP_EVENT, 0),
            event_kind: INPUT_KIND_MOUSE_BUTTON,
            modifiers: 0,
            code_or_buttons: buttons as u32,
            x_or_ch: x,
            y_or_flags: y,
        }
    }
}

/// تحديث حدود حركة مؤشر الفأرة من خادم العرض (`24` بايت)
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PointerBoundsMsg {
    pub hdr: MsgHeader,
    pub width: u32,
    pub height: u32,
}

impl PointerBoundsMsg {
    pub const fn new(width: u32, height: u32) -> Self {
        Self {
            hdr: MsgHeader::new(INPUT_OP_SET_POINTER_BOUNDS, 0),
            width,
            height,
        }
    }
}

const _: () = {
    assert!(core::mem::size_of::<InputEventMsg>() == 32);
    assert!(core::mem::size_of::<PointerBoundsMsg>() == 24);
};
