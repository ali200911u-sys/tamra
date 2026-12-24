// SPDX-License-Identifier: LicenseRef-Custom
// Copyright (c) 2026 Qtoom & Ameen. All rights reserved.

//! ربط ذاكرة الشاشة العتادية (`UEFI Framebuffer`) عبر `DeviceMap` ونمط `Write-Combining`.

extern crate alloc;

use alloc::vec;
use alloc::vec::Vec;
use display_fb::{FramebufferSink, PixelFormat};
use libtamra::boot::fb_info;
use libtamra::dev::dev_map;
use qet4_abi::errno;
use qet4_abi::syscall::FbInfo;

/// عنوان افتراضي مخصّص لخريطة `Framebuffer` في النصف الأعلى من فضاء مستخدم الـ 128 GB
const FB_USER_VIRT_HINT: u64 = 0x0000_0018_0000_0000;

pub struct HwFramebuffer {
    info: FbInfo,
    fmt: PixelFormat,
    virt_base: *mut u8,
    mapped_bytes: usize,
    staging_bytes: Vec<u8>,
}

impl HwFramebuffer {
    pub fn open() -> Result<Self, i64> {
        let info = fb_info()?;
        let phys = info.phys_addr();
        let total = info.total_bytes();
        if phys == 0 || total == 0 || info.width == 0 || info.height == 0 {
            return Err(errno::ENOTSUP);
        }
        let fmt = PixelFormat::from_fb(&info).ok_or(errno::EINVAL)?;
        let phys_page = phys & !0xFFFu64;
        let phys_off = (phys & 0xFFFu64) as usize;
        let map_bytes = phys_off.saturating_add(total);
        let mapped_virt = dev_map(phys_page, map_bytes, FB_USER_VIRT_HINT)?;

        let row_bytes = (info.width as usize).saturating_mul(fmt.bytes_pp as usize);
        Ok(Self {
            info,
            fmt,
            virt_base: (mapped_virt + phys_off as u64) as *mut u8,
            mapped_bytes: total,
            staging_bytes: vec![0u8; row_bytes],
        })
    }

    pub const fn info(&self) -> FbInfo {
        self.info
    }

    pub const fn width(&self) -> u32 {
        self.info.width
    }

    pub const fn height(&self) -> u32 {
        self.info.height
    }

    pub const fn pitch(&self) -> u32 {
        self.info.pitch
    }
}

impl FramebufferSink for HwFramebuffer {
    fn format(&self) -> PixelFormat {
        self.fmt
    }

    fn write_row(&mut self, y: u32, x: u32, argb_row: &[u32], fmt: &PixelFormat) {
        if y >= self.info.height || x >= self.info.width || argb_row.is_empty() {
            return;
        }
        let max_w = (self.info.width - x) as usize;
        let px_count = argb_row.len().min(max_w);
        let bpp = fmt.bytes_pp as usize;
        let row_off = (y as usize) * (self.info.pitch as usize) + (x as usize) * bpp;
        let byte_len = px_count * bpp;
        if row_off.saturating_add(byte_len) > self.mapped_bytes {
            return;
        }

        // مسار سريع بدون تحويل إذا كانت الشاشة BGRX 32-bit والمؤشر محاذياً لـ 4 بايتات
        if fmt.is_native_bgrx32() && (row_off & 3) == 0 && (self.virt_base as usize & 3) == 0 {
            // SAFETY: `dev_map` mapped `[virt_base..virt_base+mapped_bytes)` WRITABLE+WC; `row_off+byte_len <= mapped_bytes`.
            unsafe {
                let dst = self.virt_base.add(row_off) as *mut u32;
                core::ptr::copy_nonoverlapping(argb_row.as_ptr(), dst, px_count);
            }
            return;
        }

        fmt.encode_row_bytes(&argb_row[..px_count], &mut self.staging_bytes[..byte_len]);
        // SAFETY: `row_off + byte_len <= self.mapped_bytes` within mapped Write-Combining VRAM.
        unsafe {
            core::ptr::copy_nonoverlapping(
                self.staging_bytes.as_ptr(),
                self.virt_base.add(row_off),
                byte_len,
            );
        }
    }
}
