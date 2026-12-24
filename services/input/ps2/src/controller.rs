// SPDX-License-Identifier: LicenseRef-Custom
// Copyright (c) 2026 Qtoom & Ameen. All rights reserved.

//! منطق متحكم `i8042 PS/2` المجرد (`0 unsafe`, `0 syscalls`) عبر سمة [`PortIo`].

pub const PS2_DATA: u16 = 0x60;
pub const PS2_STATUS: u16 = 0x64;
pub const PS2_CMD: u16 = 0x64;

pub const STATUS_OBF: u8 = 1 << 0;
pub const STATUS_IBF: u8 = 1 << 1;
pub const STATUS_AUXB: u8 = 1 << 5;

const CMD_READ_CFG: u8 = 0x20;
const CMD_WRITE_CFG: u8 = 0x60;
const CMD_DISABLE_AUX: u8 = 0xA7;
const CMD_ENABLE_AUX: u8 = 0xA8;
const CMD_DISABLE_KBD: u8 = 0xAD;
const CMD_ENABLE_KBD: u8 = 0xAE;
const CMD_WRITE_AUX: u8 = 0xD4;

const CFG_IRQ1: u8 = 1 << 0;
const CFG_IRQ12: u8 = 1 << 1;
const CFG_DISABLE_KBD_CLK: u8 = 1 << 4;
const CFG_DISABLE_AUX_CLK: u8 = 1 << 5;
const CFG_TRANSLATE_SET1: u8 = 1 << 6;

const DEV_CMD_SET_DEFAULTS: u8 = 0xF6;
const DEV_CMD_ENABLE_SCAN: u8 = 0xF4;

const MAX_WAIT_ITERS: usize = 20_000;

/// واجهة منافذ I/O مجردة تسمح باختبار منطق `i8042` دون عتاد حقيقي.
pub trait PortIo {
    fn in8(&mut self, port: u16) -> u8;
    fn out8(&mut self, port: u16, val: u8);
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ps2Byte {
    Keyboard(u8),
    Mouse(u8),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InitReport {
    pub flushed: usize,
    pub kbd_enabled: bool,
    pub mouse_enabled: bool,
}

fn wait_write_ready<P: PortIo>(io: &mut P) -> bool {
    for _ in 0..MAX_WAIT_ITERS {
        if (io.in8(PS2_STATUS) & STATUS_IBF) == 0 {
            return true;
        }
    }
    false
}

fn wait_read_ready<P: PortIo>(io: &mut P) -> bool {
    for _ in 0..MAX_WAIT_ITERS {
        if (io.in8(PS2_STATUS) & STATUS_OBF) != 0 {
            return true;
        }
    }
    false
}

fn send_cmd<P: PortIo>(io: &mut P, cmd: u8) -> bool {
    if !wait_write_ready(io) {
        return false;
    }
    io.out8(PS2_CMD, cmd);
    true
}

fn send_data<P: PortIo>(io: &mut P, data: u8) -> bool {
    if !wait_write_ready(io) {
        return false;
    }
    io.out8(PS2_DATA, data);
    true
}

fn read_data<P: PortIo>(io: &mut P) -> Option<u8> {
    if wait_read_ready(io) {
        Some(io.in8(PS2_DATA))
    } else {
        None
    }
}

/// تفريغ أي بايتات قديمة في طابور `i8042` قبل تفعيل المقاطعات الحافة.
pub fn flush_output<P: PortIo>(io: &mut P, max_bytes: usize) -> usize {
    let mut n = 0usize;
    while n < max_bytes && (io.in8(PS2_STATUS) & STATUS_OBF) != 0 {
        let _ = io.in8(PS2_DATA);
        n += 1;
    }
    n
}

/// قراءة بايت واحد جاهز من متحكم `i8042` وتصنيفه لوحة مفاتيح أم فأرة (`AUXB`).
pub fn poll_next_byte<P: PortIo>(io: &mut P) -> Option<Ps2Byte> {
    let status = io.in8(PS2_STATUS);
    if (status & STATUS_OBF) == 0 {
        return None;
    }
    let b = io.in8(PS2_DATA);
    if (status & STATUS_AUXB) != 0 {
        Some(Ps2Byte::Mouse(b))
    } else {
        Some(Ps2Byte::Keyboard(b))
    }
}

fn write_mouse_cmd<P: PortIo>(io: &mut P, cmd: u8) -> bool {
    send_cmd(io, CMD_WRITE_AUX) && send_data(io, cmd) && read_data(io).is_some()
}

/// تهيئة متحكم `i8042` لتمكين لوحة المفاتيح (`IRQ 1`, Set 1 Translation) والفأرة (`IRQ 12`).
pub fn init_i8042<P: PortIo>(io: &mut P, want_mouse: bool) -> InitReport {
    let _ = send_cmd(io, CMD_DISABLE_KBD);
    let _ = send_cmd(io, CMD_DISABLE_AUX);
    let mut flushed = flush_output(io, 64);

    let mut cfg = CFG_IRQ1 | CFG_TRANSLATE_SET1;
    if send_cmd(io, CMD_READ_CFG) {
        if let Some(raw_cfg) = read_data(io) {
            cfg = raw_cfg;
        }
    }
    cfg |= CFG_IRQ1 | CFG_TRANSLATE_SET1;
    cfg &= !CFG_DISABLE_KBD_CLK;
    if want_mouse {
        cfg |= CFG_IRQ12;
        cfg &= !CFG_DISABLE_AUX_CLK;
    } else {
        cfg &= !CFG_IRQ12;
    }

    let _ = send_cmd(io, CMD_WRITE_CFG);
    let _ = send_data(io, cfg);

    let kbd_enabled = send_cmd(io, CMD_ENABLE_KBD);
    if kbd_enabled && send_data(io, DEV_CMD_ENABLE_SCAN) {
        let _ = read_data(io);
    }

    let mut mouse_enabled = false;
    if want_mouse && send_cmd(io, CMD_ENABLE_AUX) {
        let _ = write_mouse_cmd(io, DEV_CMD_SET_DEFAULTS);
        mouse_enabled = write_mouse_cmd(io, DEV_CMD_ENABLE_SCAN);
    }

    flushed += flush_output(io, 64);
    InitReport {
        flushed,
        kbd_enabled,
        mouse_enabled,
    }
}
