// SPDX-License-Identifier: LicenseRef-Custom
// Copyright (c) 2026 Qtoom & Ameen. All rights reserved.

//! خط العرض النقطي المدمج `PSF1 8x16` (`Terminus Font` — SIL OFL 1.1).

pub const CHAR_W: usize = 8;
pub const CHAR_H: usize = 16;
const PSF1_HEADER_SIZE: usize = 4;

static FONT_DATA: &[u8] = include_bytes!("font_data.psf");

const _: () = {
    const PSF1_MAGIC0: u8 = 0x36;
    const PSF1_MAGIC1: u8 = 0x04;
    const EXPECTED: usize = PSF1_HEADER_SIZE + 256 * CHAR_H;
    assert!(FONT_DATA.len() >= EXPECTED, "invalid PSF1 font blob size");
    assert!(
        FONT_DATA[0] == PSF1_MAGIC0 && FONT_DATA[1] == PSF1_MAGIC1,
        "invalid PSF1 font magic"
    );
};

#[inline]
pub fn glyph(ch: u8) -> &'static [u8] {
    let off = PSF1_HEADER_SIZE + (ch as usize) * CHAR_H;
    &FONT_DATA[off..off + CHAR_H]
}

#[inline(always)]
pub const fn glyph_pixel_on(row_byte: u8, col: usize) -> bool {
    col < CHAR_W && ((row_byte >> (7 - col)) & 1) != 0
}
