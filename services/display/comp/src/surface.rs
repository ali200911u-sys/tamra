// SPDX-License-Identifier: LicenseRef-Custom
// Copyright (c) 2026 Qtoom & Ameen. All rights reserved.

//! جدول الأسطح المعزول بشارة العميل (`Badge Isolation`) وحساب حدود النوافذ.

use display_fb::Rect;
use qet4_abi::errno;
use tamra_proto::BADGE_SUPERVISOR;
use tamra_proto::display::{
    SURFACE_FLAG_ALPHA, SURFACE_FLAG_DECORATED, SURFACE_FLAG_VISIBLE,
};

pub const MAX_TOTAL_SURFACES: usize = 64;
pub const MAX_SURFACES_PER_CLIENT: usize = 16;
pub const MAX_SURFACE_DIM: u32 = 4096;
pub const TITLEBAR_H: i32 = 22;
pub const BORDER_PX: i32 = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Surface {
    pub id: u32,
    pub owner_badge: u64,
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    pub visible: bool,
    pub alpha: bool,
    pub decorated: bool,
    pub z_order: u32,
}

impl Surface {
    pub fn content_rect(&self) -> Rect {
        Rect::new(self.x, self.y, self.width, self.height)
    }

    pub fn outer_rect(&self) -> Rect {
        if !self.decorated {
            return self.content_rect();
        }
        Rect::new(
            self.x.saturating_sub(BORDER_PX),
            self.y.saturating_sub(TITLEBAR_H + BORDER_PX),
            self.width.saturating_add((BORDER_PX * 2) as u32),
            self.height.saturating_add((TITLEBAR_H + BORDER_PX * 2) as u32),
        )
    }

    pub fn apply_flags(&mut self, flags: u32) {
        self.visible = (flags & SURFACE_FLAG_VISIBLE) != 0;
        self.alpha = (flags & SURFACE_FLAG_ALPHA) != 0;
        self.decorated = (flags & SURFACE_FLAG_DECORATED) != 0;
    }

    pub fn authorize(&self, caller_badge: u64) -> Result<(), i64> {
        if caller_badge == BADGE_SUPERVISOR || self.owner_badge == caller_badge {
            Ok(())
        } else {
            Err(errno::EACCES)
        }
    }
}
