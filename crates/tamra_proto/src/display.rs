// SPDX-License-Identifier: LicenseRef-Custom
// Copyright (c) 2026 Qtoom & Ameen. All rights reserved.

//! عقد العرض والأسطح والنوافذ بين خدمة `display` وبرامج نظام «تمرة».

use crate::MsgHeader;

pub const DISPLAY_OP_GET_INFO: u16 = 0x301;
pub const DISPLAY_OP_CREATE_SURFACE: u16 = 0x302;
pub const DISPLAY_OP_DESTROY_SURFACE: u16 = 0x303;
pub const DISPLAY_OP_COMMIT_RECT: u16 = 0x304;
pub const DISPLAY_OP_SET_PROPS: u16 = 0x305;
pub const DISPLAY_OP_SET_CURSOR: u16 = 0x306;

/// رايات خصائص السطح (`SurfacePropsMsg::flags`)
pub const SURFACE_FLAG_VISIBLE: u32 = 1 << 0;
pub const SURFACE_FLAG_ALPHA: u32 = 1 << 1;
pub const SURFACE_FLAG_RAISE: u32 = 1 << 2;
pub const SURFACE_FLAG_DECORATED: u32 = 1 << 3;

/// معلومات شاشة العرض الأساسية المُعادة من `DISPLAY_OP_GET_INFO` (`32` بايت)
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DisplayInfoMsg {
    pub hdr: MsgHeader,
    pub width: u32,
    pub height: u32,
    pub pitch: u32,
    pub format: u32,
}

impl DisplayInfoMsg {
    pub const fn empty(status: i64) -> Self {
        Self {
            hdr: MsgHeader::new(DISPLAY_OP_GET_INFO, status),
            width: 0,
            height: 0,
            pitch: 0,
            format: 0,
        }
    }
}

/// طلب أو رد إنشاء/تعديل/تدمير سطح أو تحريك مؤشر الفأرة (`40` بايت)
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SurfacePropsMsg {
    pub hdr: MsgHeader,
    pub surface_id: u32,
    pub width: u32,
    pub height: u32,
    pub x: i32,
    pub y: i32,
    pub flags: u32,
}

impl SurfacePropsMsg {
    pub const fn new(
        op: u16,
        surface_id: u32,
        x: i32,
        y: i32,
        width: u32,
        height: u32,
        flags: u32,
    ) -> Self {
        Self {
            hdr: MsgHeader::new(op, 0),
            surface_id,
            width,
            height,
            x,
            y,
            flags,
        }
    }

    pub const fn with_status(op: u16, surface_id: u32, status: i64) -> Self {
        Self {
            hdr: MsgHeader::new(op, status),
            surface_id,
            width: 0,
            height: 0,
            x: 0,
            y: 0,
            flags: 0,
        }
    }
}

/// إشعار تحديث مستطيل داخل سطح موجود (`32` بايت)
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SurfaceRectMsg {
    pub hdr: MsgHeader,
    pub surface_id: u32,
    pub x: u16,
    pub y: u16,
    pub w: u16,
    pub h: u16,
    pub _pad: u32,
}

impl SurfaceRectMsg {
    pub const fn commit(surface_id: u32, x: u16, y: u16, w: u16, h: u16) -> Self {
        Self {
            hdr: MsgHeader::new(DISPLAY_OP_COMMIT_RECT, 0),
            surface_id,
            x,
            y,
            w,
            h,
            _pad: 0,
        }
    }
}

const _: () = {
    assert!(core::mem::size_of::<DisplayInfoMsg>() == 32);
    assert!(core::mem::size_of::<SurfacePropsMsg>() == 40);
    assert!(core::mem::size_of::<SurfaceRectMsg>() == 32);
};
