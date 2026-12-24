// SPDX-License-Identifier: LicenseRef-Custom
// Copyright (c) 2026 Qtoom & Ameen. All rights reserved.

//! مخزن البكسلات الخلفي (`Backbuffer`) وواجهة الإخراج [`FramebufferSink`] دون أي `unsafe`.

extern crate alloc;

use alloc::vec;
use alloc::vec::Vec;
use qet4_abi::syscall::FbInfo;

use crate::format::PixelFormat;
use crate::rect::Rect;

/// قناة إخراج مجردة يطبّقها منفذ العتاد (`fb_hw`) أو منفذ الاختبار في الذاكرة.
pub trait FramebufferSink {
    fn format(&self) -> PixelFormat;
    fn write_row(&mut self, y: u32, x: u32, argb_row: &[u32], fmt: &PixelFormat);
}

/// مخزن إطار خلفي موحّد بصيغة `ARGB8888` لتجنب القراءة البطيئة من `MMIO VRAM`.
pub struct Backbuffer {
    width: u32,
    height: u32,
    pixels: Vec<u32>,
}

impl Backbuffer {
    pub fn new(width: u32, height: u32) -> Option<Self> {
        let len = (width as usize).checked_mul(height as usize)?;
        if len == 0 || width > 8192 || height > 8192 {
            return None;
        }
        Some(Self {
            width,
            height,
            pixels: vec![0u32; len],
        })
    }

    #[inline]
    pub const fn width(&self) -> u32 {
        self.width
    }

    #[inline]
    pub const fn height(&self) -> u32 {
        self.height
    }

    #[inline]
    pub const fn stride(&self) -> usize {
        self.width as usize
    }

    pub fn pixels(&self) -> &[u32] {
        &self.pixels
    }

    pub fn pixels_mut(&mut self) -> &mut [u32] {
        &mut self.pixels
    }

    /// نسخ المستطيل المتغيّر فقط إلى منفذ العرض الحقيقي (`Dirty Blit`).
    pub fn present_rect<S: FramebufferSink>(&self, sink: &mut S, dirty: Rect) -> usize {
        let r = dirty.clamp_screen(self.width, self.height);
        if r.is_empty() {
            return 0;
        }
        let fmt = sink.format();
        let x0 = r.x as u32;
        let y0 = r.y as u32;
        let stride = self.width as usize;
        for row_off in 0..r.h {
            let y = y0 + row_off;
            let start = (y as usize) * stride + (x0 as usize);
            let end = start + (r.w as usize);
            sink.write_row(y, x0, &self.pixels[start..end], &fmt);
        }
        (r.w as usize).saturating_mul(r.h as usize)
    }

    /// بصمة سريعة للتحقق من سلامة المحتوى المرئي دون فحص كامل الـ VRAM.
    pub fn checksum_fnv1a(&self) -> u64 {
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        let step = (self.pixels.len() / 2048).max(1);
        let mut idx = 0usize;
        while idx < self.pixels.len() {
            h ^= self.pixels[idx] as u64;
            h = h.wrapping_mul(0x100_0000_01b3);
            idx += step;
        }
        h
    }
}

/// منفذ إخراج اختباري داخل الذاكرة العادية للتحقق على Linux بدون عتاد.
pub struct MemorySink {
    pub info: FbInfo,
    pub fmt: PixelFormat,
    pub raw: Vec<u8>,
}

impl MemorySink {
    pub fn new(width: u32, height: u32, fmt: PixelFormat) -> Self {
        let pitch = width * fmt.bytes_pp as u32;
        let info = FbInfo {
            width,
            height,
            pitch,
            fmt: (fmt.bytes_pp as u32)
                | ((fmt.r_pos as u32) << 8)
                | ((fmt.g_pos as u32) << 16)
                | ((fmt.b_pos as u32) << 24),
            phys_lo: 0,
            phys_hi: 0,
        };
        Self {
            info,
            fmt,
            raw: vec![0u8; (pitch as usize) * (height as usize)],
        }
    }
}

impl FramebufferSink for MemorySink {
    fn format(&self) -> PixelFormat {
        self.fmt
    }

    fn write_row(&mut self, y: u32, x: u32, argb_row: &[u32], fmt: &PixelFormat) {
        let row_off = (y as usize) * (self.info.pitch as usize) + (x as usize) * (fmt.bytes_pp as usize);
        let end_off = row_off + argb_row.len() * (fmt.bytes_pp as usize);
        if end_off <= self.raw.len() {
            fmt.encode_row_bytes(argb_row, &mut self.raw[row_off..end_off]);
        }
    }
}
