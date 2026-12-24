// SPDX-License-Identifier: LicenseRef-Custom
// Copyright (c) 2026 Qtoom & Ameen. All rights reserved.

//! مجمّع حزم الفأرة القياسية (`PS/2 3-byte packet decoder`, `0 unsafe`).

const PKT_SYNC_BIT: u8 = 1 << 3;
const PKT_X_SIGN: u8 = 1 << 4;
const PKT_Y_SIGN: u8 = 1 << 5;
const PKT_X_OVERFLOW: u8 = 1 << 6;
const PKT_Y_OVERFLOW: u8 = 1 << 7;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MousePacket {
    /// الإزاحة الأفقية (موجب لليمين)
    pub dx: i16,
    /// الإزاحة الرأسية بإحداثيات PS/2 (موجب للأعلى)
    pub dy: i16,
    /// قناع الأزرار: بت 0 أيسر، بت 1 أيمن، بت 2 أوسط
    pub buttons: u8,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct MouseDecoder {
    bytes: [u8; 3],
    phase: u8,
}

impl MouseDecoder {
    pub const fn new() -> Self {
        Self {
            bytes: [0; 3],
            phase: 0,
        }
    }

    pub fn reset(&mut self) {
        self.phase = 0;
    }

    pub fn feed(&mut self, byte: u8) -> Option<MousePacket> {
        match self.phase {
            0 => {
                // بايت المزامنة الأول يجب أن يكون فيه البت 3 مرفوعاً.
                if (byte & PKT_SYNC_BIT) == 0 {
                    return None;
                }
                self.bytes[0] = byte;
                self.phase = 1;
                None
            }
            1 => {
                self.bytes[1] = byte;
                self.phase = 2;
                None
            }
            _ => {
                self.bytes[2] = byte;
                self.phase = 0;
                let b0 = self.bytes[0];
                if (b0 & (PKT_X_OVERFLOW | PKT_Y_OVERFLOW)) != 0 {
                    return None;
                }
                let raw_x = self.bytes[1] as i16;
                let raw_y = self.bytes[2] as i16;
                let dx = if (b0 & PKT_X_SIGN) != 0 {
                    raw_x - 256
                } else {
                    raw_x
                };
                let dy = if (b0 & PKT_Y_SIGN) != 0 {
                    raw_y - 256
                } else {
                    raw_y
                };
                Some(MousePacket {
                    dx,
                    dy,
                    buttons: b0 & 0x07,
                })
            }
        }
    }
}
