// SPDX-License-Identifier: LicenseRef-Custom
// Copyright (c) 2026 Qtoom & Ameen. All rights reserved.

//! ترويسة الإطارات الثابتة والمحاذاة داخل حلقة `SpscRing` (`0 unsafe`).

/// حجم ترويسة إطار واحد بالبايت (`len: u16`, `op: u16`, `flags: u32`).
pub const FRAME_HDR_SIZE: usize = 8;

/// المحاذاة الداخلية لكل إطار في الحلقة (8 بايت).
pub const FRAME_ALIGN: usize = 8;

/// ترويسة إطار داخل حلقة التدفق المباشر (`8` بايت).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RingFrameHdr {
    pub len: u16,
    pub op: u16,
    pub flags: u32,
}

impl RingFrameHdr {
    pub const fn new(op: u16, flags: u32, len: u16) -> Self {
        Self { len, op, flags }
    }

    pub fn to_le_bytes(self) -> [u8; FRAME_HDR_SIZE] {
        let mut out = [0u8; FRAME_HDR_SIZE];
        let l = self.len.to_le_bytes();
        let o = self.op.to_le_bytes();
        let f = self.flags.to_le_bytes();
        out[0] = l[0];
        out[1] = l[1];
        out[2] = o[0];
        out[3] = o[1];
        out[4] = f[0];
        out[5] = f[1];
        out[6] = f[2];
        out[7] = f[3];
        out
    }

    pub fn from_le_bytes(raw: [u8; FRAME_HDR_SIZE]) -> Self {
        Self {
            len: u16::from_le_bytes([raw[0], raw[1]]),
            op: u16::from_le_bytes([raw[2], raw[3]]),
            flags: u32::from_le_bytes([raw[4], raw[5], raw[6], raw[7]]),
        }
    }
}

/// إجمالي البايتات المحجوزة في الحلقة لإطار طوله `payload_len` (شاملةً الترويسة والحشو لـ `8` بايت).
#[inline]
pub const fn aligned_frame_bytes(payload_len: usize) -> usize {
    let raw = FRAME_HDR_SIZE.saturating_add(payload_len);
    (raw + (FRAME_ALIGN - 1)) & !(FRAME_ALIGN - 1)
}
