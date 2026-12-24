// SPDX-License-Identifier: LicenseRef-Custom
// Copyright (c) 2026 Qtoom & Ameen. All rights reserved.

//! تحويل صيغ الألوان بين `ARGB8888` القياسي وصيغة [`FbInfo`](qet4_abi::syscall::FbInfo) العتادية.

use qet4_abi::syscall::FbInfo;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PixelLayout {
    Bgrx32,
    Rgbx32,
    Generic32,
    Bgr24,
    Rgb24,
    Generic24,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PixelFormat {
    pub bytes_pp: u8,
    pub r_pos: u8,
    pub g_pos: u8,
    pub b_pos: u8,
    pub layout: PixelLayout,
}

impl PixelFormat {
    pub fn from_fb(fb: &FbInfo) -> Option<Self> {
        let bytes_pp = fb.bytes_pp();
        let r_pos = fb.r_pos();
        let g_pos = fb.g_pos();
        let b_pos = fb.b_pos();
        if r_pos > 24 || g_pos > 24 || b_pos > 24 {
            return None;
        }
        let layout = match bytes_pp {
            4 => {
                if b_pos == 0 && g_pos == 8 && r_pos == 16 {
                    PixelLayout::Bgrx32
                } else if r_pos == 0 && g_pos == 8 && b_pos == 16 {
                    PixelLayout::Rgbx32
                } else {
                    PixelLayout::Generic32
                }
            }
            3 => {
                if b_pos == 0 && g_pos == 8 && r_pos == 16 {
                    PixelLayout::Bgr24
                } else if r_pos == 0 && g_pos == 8 && b_pos == 16 {
                    PixelLayout::Rgb24
                } else {
                    PixelLayout::Generic24
                }
            }
            _ => return None,
        };
        Some(Self {
            bytes_pp,
            r_pos,
            g_pos,
            b_pos,
            layout,
        })
    }

    pub const fn is_native_bgrx32(&self) -> bool {
        matches!(self.layout, PixelLayout::Bgrx32)
    }

    #[inline(always)]
    pub const fn pack_u32(&self, argb: u32) -> u32 {
        match self.layout {
            PixelLayout::Bgrx32 | PixelLayout::Bgr24 => argb & 0x00FF_FFFF,
            PixelLayout::Rgbx32 | PixelLayout::Rgb24 => {
                let r = (argb >> 16) & 0xFF;
                let g = (argb >> 8) & 0xFF;
                let b = argb & 0xFF;
                r | (g << 8) | (b << 16)
            }
            PixelLayout::Generic32 | PixelLayout::Generic24 => {
                let r = (argb >> 16) & 0xFF;
                let g = (argb >> 8) & 0xFF;
                let b = argb & 0xFF;
                (r << self.r_pos) | (g << self.g_pos) | (b << self.b_pos)
            }
        }
    }

    /// تحويل صف كامل من بكسلات `ARGB8888` إلى بايتات مصفوفة الشاشة المتوافقة مع `FbInfo`.
    pub fn encode_row_bytes(&self, src_argb: &[u32], dst_bytes: &mut [u8]) {
        let bpp = self.bytes_pp as usize;
        let max_px = src_argb.len().min(dst_bytes.len() / bpp);
        if bpp == 4 {
            for (i, &px) in src_argb[..max_px].iter().enumerate() {
                let packed = self.pack_u32(px).to_le_bytes();
                let off = i * 4;
                dst_bytes[off..off + 4].copy_from_slice(&packed);
            }
        } else if bpp == 3 {
            for (i, &px) in src_argb[..max_px].iter().enumerate() {
                let packed = self.pack_u32(px);
                let off = i * 3;
                dst_bytes[off] = (packed & 0xFF) as u8;
                dst_bytes[off + 1] = ((packed >> 8) & 0xFF) as u8;
                dst_bytes[off + 2] = ((packed >> 16) & 0xFF) as u8;
            }
        }
    }
}
