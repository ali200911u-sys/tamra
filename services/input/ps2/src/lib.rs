// SPDX-License-Identifier: LicenseRef-Custom
// Copyright (c) 2026 Qtoom & Ameen. All rights reserved.

//! # input_ps2 — نواة متحكم `i8042` ومفكك حزم الفأرة النقي لنظام «تمرة»
//!
//! حزمة `no_std` خالصة (`0 unsafe`, `0 syscalls`).

#![no_std]

pub mod controller;
pub mod mouse;

pub use controller::{
    InitReport, PS2_CMD, PS2_DATA, PS2_STATUS, PortIo, Ps2Byte, STATUS_AUXB, STATUS_IBF,
    STATUS_OBF, flush_output, init_i8042, poll_next_byte,
};
pub use mouse::{MouseDecoder, MousePacket};

#[cfg(test)]
mod tests {
    use super::*;
    extern crate alloc;
    use alloc::collections::VecDeque;

    struct MockIo {
        status: u8,
        in_queue: VecDeque<(u8, u8)>, // (status_flags, data_byte)
        writes: VecDeque<(u16, u8)>,
        cfg: u8,
    }

    impl PortIo for MockIo {
        fn in8(&mut self, port: u16) -> u8 {
            match port {
                PS2_STATUS => {
                    if let Some((st, _)) = self.in_queue.front() {
                        *st | STATUS_OBF
                    } else {
                        self.status
                    }
                }
                PS2_DATA => {
                    if let Some((_, b)) = self.in_queue.pop_front() {
                        b
                    } else {
                        0
                    }
                }
                _ => 0,
            }
        }

        fn out8(&mut self, port: u16, val: u8) {
            self.writes.push_back((port, val));
            if port == PS2_CMD && val == 0x20 {
                self.in_queue.push_back((0, self.cfg));
            } else if port == PS2_DATA && self.writes.len() >= 2 {
                if self.writes[self.writes.len() - 2] == (PS2_CMD, 0x60) {
                    self.cfg = val;
                } else if self.writes[self.writes.len() - 2] == (PS2_CMD, 0xD4) {
                    self.in_queue.push_back((STATUS_AUXB, 0xFA));
                } else if val == 0xF4 {
                    self.in_queue.push_back((0, 0xFA));
                }
            }
        }
    }

    #[test]
    fn mouse_packet_sync_sign_and_overflow() {
        let mut dec = MouseDecoder::new();
        // Byte missing sync bit (0x08) must be skipped safely.
        assert_eq!(dec.feed(0x00), None);
        // Valid packet: buttons=left(1), dx=+5, dy=-3 (sign bit 0x20, raw 0xFD=253 -> 253-256=-3).
        assert_eq!(dec.feed(0x08 | 0x01 | 0x20), None);
        assert_eq!(dec.feed(5), None);
        assert_eq!(
            dec.feed(0xFD),
            Some(MousePacket {
                dx: 5,
                dy: -3,
                buttons: 1
            })
        );
        // Overflow packet (0x40) must be discarded cleanly.
        assert_eq!(dec.feed(0x08 | 0x40), None);
        assert_eq!(dec.feed(10), None);
        assert_eq!(dec.feed(10), None);
    }

    #[test]
    fn controller_routes_aux_and_enables_irq1_irq12() {
        let mut io = MockIo {
            status: 0,
            in_queue: VecDeque::from([(0, 0x99)]), // stale byte flushed on init
            writes: VecDeque::new(),
            cfg: 0x00,
        };
        let rep = init_i8042(&mut io, true);
        assert_eq!(rep.flushed, 1);
        assert!(rep.kbd_enabled);
        assert!(rep.mouse_enabled);
        assert_eq!(io.cfg & 0x03, 0x03); // IRQ1 + IRQ12 enabled

        io.in_queue.push_back((0, 0x1E));
        io.in_queue.push_back((STATUS_AUXB, 0x08));
        assert_eq!(poll_next_byte(&mut io), Some(Ps2Byte::Keyboard(0x1E)));
        assert_eq!(poll_next_byte(&mut io), Some(Ps2Byte::Mouse(0x08)));
        assert_eq!(poll_next_byte(&mut io), None);
    }
}
