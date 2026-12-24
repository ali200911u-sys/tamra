// SPDX-License-Identifier: LicenseRef-Custom
// Copyright (c) 2026 Qtoom & Ameen. All rights reserved.

//! رابط العتاد الفعلي لمتحكم `PS/2 (i8042)` فوق نداءات `libtamra::dev::ioport_in8/out8`.

use input_ps2::PortIo;
use libtamra::dev::{ioport_in8, ioport_out8};

pub struct HwPs2;

impl HwPs2 {
    pub const fn new() -> Self {
        Self
    }
}

impl PortIo for HwPs2 {
    #[inline]
    fn in8(&mut self, port: u16) -> u8 {
        ioport_in8(port).unwrap_or(0)
    }

    #[inline]
    fn out8(&mut self, port: u16, val: u8) {
        let _ = ioport_out8(port, val);
    }
}
