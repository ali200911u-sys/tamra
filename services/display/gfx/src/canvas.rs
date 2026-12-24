// SPDX-License-Identifier: LicenseRef-Custom
// Copyright (c) 2026 Qtoom & Ameen. All rights reserved.

//! محرك الرسم ثنائي الأبعاد (`Canvas`) لنظام «تمرة» فوق مصفوفة `ARGB8888` دون `unsafe`.

use display_fb::Rect;

use crate::font::{CHAR_H, CHAR_W, glyph, glyph_pixel_on};

/// مزج لون مصدر ذي قناة شفافية (`ARGB8888`) مع بكسل الخلفية (`dst`).
#[inline(always)]
pub const fn blend_argb(src: u32, dst: u32) -> u32 {
    let a = (src >> 24) & 0xFF;
    if a == 255 {
        return src | 0xFF00_0000;
    }
    if a == 0 {
        return dst;
    }
    let inv = 255 - a;
    let sr = (src >> 16) & 0xFF;
    let sg = (src >> 8) & 0xFF;
    let sb = src & 0xFF;

    let dr = (dst >> 16) & 0xFF;
    let dg = (dst >> 8) & 0xFF;
    let db = dst & 0xFF;

    let rr = (sr * a + dr * inv + 127) / 255;
    let gg = (sg * a + dg * inv + 127) / 255;
    let bb = (sb * a + db * inv + 127) / 255;
    0xFF00_0000 | (rr << 16) | (gg << 8) | bb
}

#[inline(always)]
pub const fn lerp_rgb(c0: u32, c1: u32, num: u32, den: u32) -> u32 {
    if den == 0 {
        return c0;
    }
    let n = if num > den { den } else { num };
    let inv = den - n;
    let r = (((c0 >> 16) & 0xFF) * inv + ((c1 >> 16) & 0xFF) * n) / den;
    let g = (((c0 >> 8) & 0xFF) * inv + ((c1 >> 8) & 0xFF) * n) / den;
    let b = ((c0 & 0xFF) * inv + (c1 & 0xFF) * n) / den;
    0xFF00_0000 | (r << 16) | (g << 8) | b
}

/// لوحة رسم مقصوصة بنطاق [`Rect`] فوق بافر `ARGB8888`.
pub struct Canvas<'a> {
    pixels: &'a mut [u32],
    width: u32,
    height: u32,
    stride: usize,
    clip: Rect,
}

impl<'a> Canvas<'a> {
    pub fn new(pixels: &'a mut [u32], width: u32, height: u32, stride: usize) -> Option<Self> {
        let min_len = (height as usize).checked_mul(stride)?;
        if pixels.len() < min_len || stride < width as usize {
            return None;
        }
        Some(Self {
            pixels,
            width,
            height,
            stride,
            clip: Rect::new(0, 0, width, height),
        })
    }

    pub fn with_clip(mut self, clip: Rect) -> Self {
        self.clip = clip.clamp_screen(self.width, self.height);
        self
    }

    pub const fn clip(&self) -> Rect {
        self.clip
    }

    #[inline(always)]
    pub fn put_pixel(&mut self, x: i32, y: i32, color: u32) {
        if x < self.clip.x
            || y < self.clip.y
            || (x as i64) >= self.clip.right_i64()
            || (y as i64) >= self.clip.bottom_i64()
        {
            return;
        }
        let idx = (y as usize) * self.stride + (x as usize);
        if idx < self.pixels.len() {
            self.pixels[idx] = color;
        }
    }

    pub fn fill_rect(&mut self, r: Rect, color: u32) {
        let cr = r.intersect(&self.clip);
        if cr.is_empty() {
            return;
        }
        let x0 = cr.x as usize;
        let x1 = x0 + cr.w as usize;
        for row in 0..cr.h as usize {
            let y = cr.y as usize + row;
            let row_start = y * self.stride;
            self.pixels[row_start + x0..row_start + x1].fill(color);
        }
    }

    pub fn fill_rect_alpha(&mut self, r: Rect, argb: u32) {
        let a = (argb >> 24) & 0xFF;
        if a == 255 {
            self.fill_rect(r, argb);
            return;
        }
        if a == 0 {
            return;
        }
        let cr = r.intersect(&self.clip);
        if cr.is_empty() {
            return;
        }
        let x0 = cr.x as usize;
        let x1 = x0 + cr.w as usize;
        for row in 0..cr.h as usize {
            let y = cr.y as usize + row;
            let row_start = y * self.stride;
            for dst in &mut self.pixels[row_start + x0..row_start + x1] {
                *dst = blend_argb(argb, *dst);
            }
        }
    }

    pub fn draw_rect_outline(&mut self, r: Rect, thickness: u32, color: u32) {
        if r.is_empty() || thickness == 0 {
            return;
        }
        let t = thickness.min(r.w).min(r.h);
        self.fill_rect(Rect::new(r.x, r.y, r.w, t), color);
        self.fill_rect(Rect::new(r.x, r.y + r.h as i32 - t as i32, r.w, t), color);
        self.fill_rect(Rect::new(r.x, r.y, t, r.h), color);
        self.fill_rect(Rect::new(r.x + r.w as i32 - t as i32, r.y, t, r.h), color);
    }

    pub fn fill_gradient_v(&mut self, area: Rect, full_h: u32, top_argb: u32, bottom_argb: u32) {
        let cr = area.intersect(&self.clip);
        if cr.is_empty() {
            return;
        }
        let denom = full_h.saturating_sub(1).max(1);
        let x0 = cr.x as usize;
        let x1 = x0 + cr.w as usize;
        for row in 0..cr.h as usize {
            let y = (cr.y as usize + row) as u32;
            let c = lerp_rgb(top_argb, bottom_argb, y, denom);
            let row_start = (y as usize) * self.stride;
            self.pixels[row_start + x0..row_start + x1].fill(c);
        }
    }

    pub fn draw_char(&mut self, x: i32, y: i32, ch: u8, fg: u32, bg: Option<u32>) {
        let glyph_rect = Rect::new(x, y, CHAR_W as u32, CHAR_H as u32);
        if glyph_rect.intersect(&self.clip).is_empty() {
            return;
        }
        let bits = glyph(ch);
        for (row, &row_byte) in bits.iter().enumerate() {
            let py = y.saturating_add(row as i32);
            for col in 0..CHAR_W {
                let px = x.saturating_add(col as i32);
                if glyph_pixel_on(row_byte, col) {
                    self.put_pixel(px, py, fg);
                } else if let Some(bg_col) = bg {
                    self.put_pixel(px, py, bg_col);
                }
            }
        }
    }

    pub fn draw_str(&mut self, mut x: i32, y: i32, s: &[u8], fg: u32, bg: Option<u32>) {
        for &b in s {
            if b == b'\n' {
                break;
            }
            self.draw_char(x, y, b, fg, bg);
            x = x.saturating_add(CHAR_W as i32);
        }
    }

    pub fn blit_argb(
        &mut self,
        dst_x: i32,
        dst_y: i32,
        src_w: u32,
        src_h: u32,
        src_pixels: &[u32],
        alpha: bool,
    ) {
        let Some(needed) = (src_w as usize).checked_mul(src_h as usize) else {
            return;
        };
        if src_pixels.len() < needed {
            return;
        }
        let dst_rect = Rect::new(dst_x, dst_y, src_w, src_h);
        let cr = dst_rect.intersect(&self.clip);
        if cr.is_empty() {
            return;
        }

        let src_x0 = (cr.x - dst_x) as usize;
        let src_y0 = (cr.y - dst_y) as usize;
        let copy_w = cr.w as usize;
        let dx0 = cr.x as usize;

        for row in 0..cr.h as usize {
            let sy = (src_y0 + row) * (src_w as usize) + src_x0;
            let dy = (cr.y as usize + row) * self.stride + dx0;
            let src_row = &src_pixels[sy..sy + copy_w];
            let dst_row = &mut self.pixels[dy..dy + copy_w];
            if alpha {
                for (d, &s) in dst_row.iter_mut().zip(src_row.iter()) {
                    *d = blend_argb(s, *d);
                }
            } else {
                dst_row.copy_from_slice(src_row);
            }
        }
    }
}
