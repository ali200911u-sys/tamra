// SPDX-License-Identifier: LicenseRef-Custom
// Copyright (c) 2026 Qtoom & Ameen. All rights reserved.

//! هندسة المستطيلات، القصّ الآمن، وتتبع المناطق المتغيرة (`DirtyRect`).

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: u32,
    pub h: u32,
}

impl Rect {
    pub const EMPTY: Self = Self {
        x: 0,
        y: 0,
        w: 0,
        h: 0,
    };

    pub const fn new(x: i32, y: i32, w: u32, h: u32) -> Self {
        Self { x, y, w, h }
    }

    #[inline]
    pub const fn is_empty(&self) -> bool {
        self.w == 0 || self.h == 0
    }

    #[inline]
    pub const fn right_i64(&self) -> i64 {
        self.x as i64 + self.w as i64
    }

    #[inline]
    pub const fn bottom_i64(&self) -> i64 {
        self.y as i64 + self.h as i64
    }

    pub fn intersect(&self, other: &Self) -> Self {
        if self.is_empty() || other.is_empty() {
            return Self::EMPTY;
        }
        let x0 = (self.x as i64).max(other.x as i64);
        let y0 = (self.y as i64).max(other.y as i64);
        let x1 = self.right_i64().min(other.right_i64());
        let y1 = self.bottom_i64().min(other.bottom_i64());
        if x1 <= x0 || y1 <= y0 {
            return Self::EMPTY;
        }
        let w = (x1 - x0).min(u32::MAX as i64) as u32;
        let h = (y1 - y0).min(u32::MAX as i64) as u32;
        Self::new(x0.clamp(i32::MIN as i64, i32::MAX as i64) as i32, y0.clamp(i32::MIN as i64, i32::MAX as i64) as i32, w, h)
    }

    pub fn clamp_screen(&self, screen_w: u32, screen_h: u32) -> Self {
        self.intersect(&Self::new(0, 0, screen_w, screen_h))
    }

    pub fn union(&self, other: &Self) -> Self {
        if self.is_empty() {
            return *other;
        }
        if other.is_empty() {
            return *self;
        }
        let x0 = (self.x as i64).min(other.x as i64);
        let y0 = (self.y as i64).min(other.y as i64);
        let x1 = self.right_i64().max(other.right_i64());
        let y1 = self.bottom_i64().max(other.bottom_i64());
        let w = (x1 - x0).clamp(0, u32::MAX as i64) as u32;
        let h = (y1 - y0).clamp(0, u32::MAX as i64) as u32;
        Self::new(
            x0.clamp(i32::MIN as i64, i32::MAX as i64) as i32,
            y0.clamp(i32::MIN as i64, i32::MAX as i64) as i32,
            w,
            h,
        )
    }
}

/// متتبع المنطقة المتضررة على الشاشة لتفادي إعادة رسم المناطق الساكنة.
#[derive(Clone, Copy, Debug)]
pub struct DirtyTracker {
    rect: Rect,
}

impl DirtyTracker {
    pub const fn new() -> Self {
        Self { rect: Rect::EMPTY }
    }

    pub fn mark(&mut self, r: Rect) {
        if !r.is_empty() {
            self.rect = self.rect.union(&r);
        }
    }

    pub fn mark_full(&mut self, w: u32, h: u32) {
        self.mark(Rect::new(0, 0, w, h));
    }

    pub fn take_clamped(&mut self, screen_w: u32, screen_h: u32) -> Option<Rect> {
        let clamped = self.rect.clamp_screen(screen_w, screen_h);
        self.rect = Rect::EMPTY;
        if clamped.is_empty() {
            None
        } else {
            Some(clamped)
        }
    }
}
