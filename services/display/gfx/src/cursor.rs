// SPDX-License-Identifier: LicenseRef-Custom
// Copyright (c) 2026 Qtoom & Ameen. All rights reserved.

//! رسم مؤشر الفأرة القياسي (`12x16`) فوق [`Canvas`](crate::canvas::Canvas).

use crate::canvas::Canvas;

pub const CURSOR_W: usize = 12;
pub const CURSOR_H: usize = 16;

// 0 = شفاف، 1 = إطار داكن، 2 = قلب أبيض ناصع
#[rustfmt::skip]
static CURSOR_SPRITE: [[u8; CURSOR_W]; CURSOR_H] = [
    [1,0,0,0,0,0,0,0,0,0,0,0],
    [1,1,0,0,0,0,0,0,0,0,0,0],
    [1,2,1,0,0,0,0,0,0,0,0,0],
    [1,2,2,1,0,0,0,0,0,0,0,0],
    [1,2,2,2,1,0,0,0,0,0,0,0],
    [1,2,2,2,2,1,0,0,0,0,0,0],
    [1,2,2,2,2,2,1,0,0,0,0,0],
    [1,2,2,2,2,2,2,1,0,0,0,0],
    [1,2,2,2,2,2,2,2,1,0,0,0],
    [1,2,2,2,2,2,2,2,2,1,0,0],
    [1,2,2,2,2,2,1,1,1,1,1,0],
    [1,2,2,1,2,2,1,0,0,0,0,0],
    [1,2,1,0,1,2,2,1,0,0,0,0],
    [1,1,0,0,1,2,2,1,0,0,0,0],
    [0,0,0,0,0,1,2,2,1,0,0,0],
    [0,0,0,0,0,1,1,1,0,0,0,0],
];

pub fn draw_cursor(canvas: &mut Canvas<'_>, x: i32, y: i32) {
    for (row, line) in CURSOR_SPRITE.iter().enumerate() {
        let py = y.saturating_add(row as i32);
        for (col, &px_kind) in line.iter().enumerate() {
            let px = x.saturating_add(col as i32);
            match px_kind {
                1 => canvas.put_pixel(px, py, 0xFF_0B_10_18),
                2 => canvas.put_pixel(px, py, 0xFF_F8_FA_FC),
                _ => {}
            }
        }
    }
}
