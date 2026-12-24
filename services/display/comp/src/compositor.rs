// SPDX-License-Identifier: LicenseRef-Custom
// Copyright (c) 2026 Qtoom & Ameen. All rights reserved.

//! محرك تركيب الطبقات، شريط حالة نظام تمرة، وإدارة النوافذ دون `unsafe`.

extern crate alloc;

use alloc::vec::Vec;
use display_fb::{Backbuffer, DirtyTracker, Rect};
use display_gfx::{CURSOR_H, CURSOR_W, Canvas, draw_cursor};
use qet4_abi::errno;
use tamra_proto::display::SURFACE_FLAG_RAISE;

use crate::surface::{
    BORDER_PX, MAX_SURFACE_DIM, MAX_SURFACES_PER_CLIENT, MAX_TOTAL_SURFACES, Surface, TITLEBAR_H,
};

pub const TOP_BAR_H: u32 = 28;

/// الحالة المركبة للشاشة: خلفية النظام + الأسطح المرتبطة + المؤشر + المناطق المتضررة.
pub struct Compositor {
    screen_w: u32,
    screen_h: u32,
    next_id: u32,
    next_z: u32,
    surfaces: Vec<Surface>,
    cursor_x: i32,
    cursor_y: i32,
    cursor_visible: bool,
    sleeping: bool,
    dirty: DirtyTracker,
    status_line: [u8; 64],
    status_len: usize,
}

impl Compositor {
    pub fn new(screen_w: u32, screen_h: u32) -> Self {
        let mut dirty = DirtyTracker::new();
        dirty.mark_full(screen_w, screen_h);
        let default_status = b"Tamra OS 0.1  |  Qet4 ABI v10  |  Ring3 Display";
        let mut status_line = [0u8; 64];
        let slen = default_status.len().min(64);
        status_line[..slen].copy_from_slice(&default_status[..slen]);

        Self {
            screen_w,
            screen_h,
            next_id: 1,
            next_z: 1,
            surfaces: Vec::new(),
            cursor_x: (screen_w / 2 + 120).min(screen_w.saturating_sub(16)) as i32,
            cursor_y: (screen_h / 2 + 64).min(screen_h.saturating_sub(16)) as i32,
            cursor_visible: true,
            sleeping: false,
            dirty,
            status_line,
            status_len: slen,
        }
    }

    pub const fn screen_w(&self) -> u32 {
        self.screen_w
    }

    pub const fn screen_h(&self) -> u32 {
        self.screen_h
    }

    pub const fn is_sleeping(&self) -> bool {
        self.sleeping
    }

    pub fn set_sleeping(&mut self, sleep: bool) {
        if self.sleeping != sleep {
            self.sleeping = sleep;
            self.dirty.mark_full(self.screen_w, self.screen_h);
        }
    }

    pub fn surface_count(&self) -> usize {
        self.surfaces.len()
    }

    pub fn set_status_text(&mut self, text: &[u8]) {
        let n = text.len().min(self.status_line.len());
        self.status_line[..n].copy_from_slice(&text[..n]);
        self.status_len = n;
        self.dirty.mark(Rect::new(0, 0, self.screen_w, TOP_BAR_H));
    }

    pub fn create_surface(
        &mut self,
        owner_badge: u64,
        x: i32,
        y: i32,
        width: u32,
        height: u32,
        flags: u32,
    ) -> Result<u32, i64> {
        if width == 0 || height == 0 || width > MAX_SURFACE_DIM || height > MAX_SURFACE_DIM {
            return Err(errno::EINVAL);
        }
        if (width as usize).checked_mul(height as usize).is_none() {
            return Err(errno::ERANGE);
        }
        if self.surfaces.len() >= MAX_TOTAL_SURFACES {
            return Err(errno::ENOSPC);
        }
        let client_count = self
            .surfaces
            .iter()
            .filter(|s| s.owner_badge == owner_badge)
            .count();
        if client_count >= MAX_SURFACES_PER_CLIENT {
            return Err(errno::ENOSPC);
        }

        let id = self.next_id;
        self.next_id = self.next_id.wrapping_add(1).max(1);
        let z_order = self.next_z;
        self.next_z = self.next_z.wrapping_add(1).max(1);

        let mut surf = Surface {
            id,
            owner_badge,
            x,
            y: y.max(TOP_BAR_H as i32 + BORDER_PX),
            width,
            height,
            visible: false,
            alpha: false,
            decorated: false,
            z_order,
        };
        surf.apply_flags(flags);
        if surf.decorated && surf.y < TOP_BAR_H as i32 + TITLEBAR_H + BORDER_PX {
            surf.y = TOP_BAR_H as i32 + TITLEBAR_H + BORDER_PX;
        }
        if surf.visible {
            self.dirty.mark(surf.outer_rect());
        }
        self.dirty.mark(Rect::new(0, 0, self.screen_w, TOP_BAR_H));
        self.surfaces.push(surf);
        Ok(id)
    }

    pub fn set_props(
        &mut self,
        caller_badge: u64,
        surface_id: u32,
        x: i32,
        y: i32,
        flags: u32,
    ) -> Result<(), i64> {
        let idx = self
            .surfaces
            .iter()
            .position(|s| s.id == surface_id)
            .ok_or(errno::ENOENT)?;
        self.surfaces[idx].authorize(caller_badge)?;

        if self.surfaces[idx].visible {
            self.dirty.mark(self.surfaces[idx].outer_rect());
        }

        let mut new_y = y.max(TOP_BAR_H as i32 + BORDER_PX);
        self.surfaces[idx].x = x;
        self.surfaces[idx].apply_flags(flags);
        if self.surfaces[idx].decorated && new_y < TOP_BAR_H as i32 + TITLEBAR_H + BORDER_PX {
            new_y = TOP_BAR_H as i32 + TITLEBAR_H + BORDER_PX;
        }
        self.surfaces[idx].y = new_y;
        if (flags & SURFACE_FLAG_RAISE) != 0 {
            self.surfaces[idx].z_order = self.next_z;
            self.next_z = self.next_z.wrapping_add(1).max(1);
        }

        if self.surfaces[idx].visible {
            self.dirty.mark(self.surfaces[idx].outer_rect());
        }
        Ok(())
    }

    pub fn commit_rect(
        &mut self,
        caller_badge: u64,
        surface_id: u32,
        rx: u16,
        ry: u16,
        rw: u16,
        rh: u16,
    ) -> Result<(), i64> {
        let surf = self
            .surfaces
            .iter()
            .find(|s| s.id == surface_id)
            .ok_or(errno::ENOENT)?;
        surf.authorize(caller_badge)?;
        if !surf.visible {
            return Ok(());
        }
        let req = Rect::new(
            surf.x.saturating_add(rx as i32),
            surf.y.saturating_add(ry as i32),
            if rw == 0 { surf.width } else { rw as u32 },
            if rh == 0 { surf.height } else { rh as u32 },
        )
        .intersect(&surf.content_rect());
        if !req.is_empty() {
            self.dirty.mark(req);
        }
        Ok(())
    }

    pub fn destroy_surface(&mut self, caller_badge: u64, surface_id: u32) -> Result<Surface, i64> {
        let idx = self
            .surfaces
            .iter()
            .position(|s| s.id == surface_id)
            .ok_or(errno::ENOENT)?;
        self.surfaces[idx].authorize(caller_badge)?;
        let removed = self.surfaces.remove(idx);
        if removed.visible {
            self.dirty.mark(removed.outer_rect());
        }
        self.dirty.mark(Rect::new(0, 0, self.screen_w, TOP_BAR_H));
        Ok(removed)
    }

    pub fn remove_by_id_unchecked(&mut self, surface_id: u32) -> Option<Surface> {
        let idx = self.surfaces.iter().position(|s| s.id == surface_id)?;
        let removed = self.surfaces.remove(idx);
        if removed.visible {
            self.dirty.mark(removed.outer_rect());
        }
        self.dirty.mark(Rect::new(0, 0, self.screen_w, TOP_BAR_H));
        Some(removed)
    }

    pub fn set_cursor(&mut self, x: i32, y: i32, visible: bool) {
        if self.cursor_visible {
            self.dirty
                .mark(Rect::new(self.cursor_x, self.cursor_y, CURSOR_W as u32, CURSOR_H as u32));
        }
        self.cursor_x = x.clamp(0, self.screen_w.saturating_sub(1) as i32);
        self.cursor_y = y.clamp(0, self.screen_h.saturating_sub(1) as i32);
        self.cursor_visible = visible;
        if visible {
            self.dirty
                .mark(Rect::new(self.cursor_x, self.cursor_y, CURSOR_W as u32, CURSOR_H as u32));
        }
    }

    /// تركيب كامل المشهد داخل المستطيل المتغيّر فقط وإرجاع المستطيل اللازم للنسخ للشاشة.
    pub fn compose<'a, F>(&mut self, bb: &mut Backbuffer, mut pixel_lookup: F) -> Option<Rect>
    where
        F: FnMut(u32) -> Option<&'a [u32]>,
    {
        let dirty = self.dirty.take_clamped(self.screen_w, self.screen_h)?;
        let w = bb.width();
        let h = bb.height();
        let stride = bb.stride();
        let mut canvas = Canvas::new(bb.pixels_mut(), w, h, stride)?.with_clip(dirty);

        if self.sleeping {
            canvas.fill_rect(dirty, 0xFF_02_06_17);
            return Some(dirty);
        }

        // 1) خلفية سطح المكتب وشعار «تمرة»
        let desktop_area = Rect::new(0, TOP_BAR_H as i32, w, h.saturating_sub(TOP_BAR_H));
        canvas.fill_gradient_v(desktop_area, h, 0xFF_0B_1E_2D, 0xFF_13_30_45);
        draw_desktop_emblem(&mut canvas, w, h);

        // 2) رسم الأسطح الظاهرة حسب ترتيب العمق Z-Order (من الخلف للأمام)
        self.surfaces.sort_by_key(|s| s.z_order);
        for surf in self.surfaces.iter() {
            if !surf.visible {
                continue;
            }
            if surf.outer_rect().intersect(&dirty).is_empty() {
                continue;
            }
            if surf.decorated {
                draw_window_frame(&mut canvas, surf);
            }
            if let Some(src_px) = pixel_lookup(surf.id) {
                canvas.blit_argb(
                    surf.x,
                    surf.y,
                    surf.width,
                    surf.height,
                    src_px,
                    surf.alpha,
                );
            }
        }

        // 3) شريط الحالة العلوي الثابت
        if dirty.y < TOP_BAR_H as i32 {
            draw_top_bar(
                &mut canvas,
                w,
                &self.status_line[..self.status_len],
                self.surfaces.len(),
            );
        }

        // 4) مؤشر الماوس أعلى جميع الطبقات
        if self.cursor_visible {
            let crect = Rect::new(self.cursor_x, self.cursor_y, CURSOR_W as u32, CURSOR_H as u32);
            if !crect.intersect(&dirty).is_empty() {
                draw_cursor(&mut canvas, self.cursor_x, self.cursor_y);
            }
        }

        Some(dirty)
    }
}

fn draw_window_frame(canvas: &mut Canvas<'_>, surf: &Surface) {
    let outer = surf.outer_rect();
    canvas.fill_rect(
        Rect::new(outer.x, outer.y, outer.w, TITLEBAR_H as u32 + BORDER_PX as u32),
        0xFF_1E_29_3B,
    );
    canvas.fill_rect(
        Rect::new(
            outer.x,
            outer.y + TITLEBAR_H + BORDER_PX - 2,
            outer.w,
            2,
        ),
        0xFF_D9_77_06,
    );
    canvas.draw_rect_outline(outer, BORDER_PX as u32, 0xFF_47_55_69);

    // رقم معرف السطح المختصر في شريط عنوان النافذة
    let mut tag = [b'W', b'i', b'n', b' ', b'#', b'0', b'0'];
    let tens = ((surf.id / 10) % 10) as u8;
    let ones = (surf.id % 10) as u8;
    tag[5] = b'0' + tens;
    tag[6] = b'0' + ones;
    canvas.draw_str(outer.x + 8, outer.y + 3, &tag, 0xFF_E2_E8_F0, None);
    canvas.fill_rect(
        Rect::new(outer.x + outer.w as i32 - 16, outer.y + 6, 10, 10),
        0xFF_EF_44_44,
    );
}

fn draw_top_bar(canvas: &mut Canvas<'_>, w: u32, status: &[u8], surf_count: usize) {
    canvas.fill_rect(Rect::new(0, 0, w, TOP_BAR_H - 2), 0xFF_0F_17_2A);
    canvas.fill_rect(Rect::new(0, TOP_BAR_H as i32 - 2, w, 2), 0xFF_D9_77_06);
    canvas.draw_str(12, 6, status, 0xFF_F8_FA_FC, None);

    let mut badge_txt = *b"Win: 00";
    badge_txt[5] = b'0' + ((surf_count / 10) % 10) as u8;
    badge_txt[6] = b'0' + (surf_count % 10) as u8;
    let rx = (w as i32).saturating_sub(80);
    canvas.draw_str(rx, 6, &badge_txt, 0xFF_FB_BF_24, None);
}

fn draw_desktop_emblem(canvas: &mut Canvas<'_>, w: u32, h: u32) {
    if w < 380 || h < 180 {
        return;
    }
    let bw = 340u32;
    let bh = 86u32;
    let bx = (w.saturating_sub(bw) / 2) as i32;
    let by = (h.saturating_sub(bh) / 2) as i32;
    let box_rect = Rect::new(bx, by, bw, bh);
    canvas.fill_rect_alpha(box_rect, 0xB8_0F_17_2A);
    canvas.draw_rect_outline(box_rect, 1, 0xFF_33_41_55);
    canvas.fill_rect(Rect::new(bx, by, 4, bh), 0xFF_D9_77_06);
    canvas.draw_str(bx + 20, by + 18, b"TAMRA OS (Qet4 Microkernel)", 0xFF_F8_FA_FC, None);
    canvas.draw_str(
        bx + 20,
        by + 44,
        b"Ring 3 Compositor Active (SHM + WC)",
        0xFF_94_A3_B8,
        None,
    );
}
