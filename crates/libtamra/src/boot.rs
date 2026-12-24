// SPDX-License-Identifier: LicenseRef-Custom
// Copyright (c) 2026 Qtoom & Ameen. All rights reserved.

//! معلومات الإقلاع، أرشيف `Q4RD`، ونداءات إدارة العمليات والزمن.

use qet4_abi::errno;
use qet4_abi::layout::USER_INITRD_BASE;
use qet4_abi::syscall::{
    FbInfo, Q4RD_ENTRY_SIZE, Q4RD_HEADER_SIZE, Q4RD_MAGIC, Q4RD_MAX_ENTRIES, Q4RD_VERSION,
    SYS_EXIT, SYS_GET_BOOT_INFO, SYS_GET_FB_INFO, SYS_GET_PRIORITY, SYS_GET_TIME,
    SYS_SET_PRIORITY, SYS_SLEEP, SYS_SPAWN, SYS_WAITPID, SYS_YIELD, SpawnArgs, UserBootInfo,
};

use crate::syscall::{decode_u64, decode_unit, syscall0, syscall1, syscall4, SysResult};

pub fn boot_info() -> SysResult<UserBootInfo> {
    let mut info = UserBootInfo::zeroed();
    // SAFETY: `info` is a stack-local writable `UserBootInfo` passed to `SYS_GET_BOOT_INFO`.
    decode_unit(unsafe { syscall1(SYS_GET_BOOT_INFO, (&mut info as *mut UserBootInfo) as u64) })?;
    Ok(info)
}

pub fn fb_info() -> SysResult<FbInfo> {
    let mut info = FbInfo::zeroed();
    // SAFETY: `info` is a stack-local writable `FbInfo` passed to `SYS_GET_FB_INFO`.
    let _total = decode_u64(unsafe { syscall1(SYS_GET_FB_INFO, (&mut info as *mut FbInfo) as u64) })?;
    Ok(info)
}

pub fn monotonic_ns() -> u64 {
    // SAFETY: Stateless query `SYS_GET_TIME`.
    unsafe { syscall0(SYS_GET_TIME) }
}

pub fn sleep_ns(ns: u64) {
    // SAFETY: Invoking `SYS_SLEEP(ns)`.
    let _ = unsafe { syscall1(SYS_SLEEP, ns) };
}

pub fn yield_now() {
    // SAFETY: Invoking `SYS_YIELD`.
    let _ = unsafe { syscall0(SYS_YIELD) };
}

pub fn exit(code: u64) -> ! {
    // SAFETY: Invoking `SYS_EXIT(code)`.
    let _ = unsafe { syscall1(SYS_EXIT, code) };
    loop {
        core::hint::spin_loop();
    }
}

pub fn priority() -> u64 {
    // SAFETY: Stateless `SYS_GET_PRIORITY`.
    unsafe { syscall0(SYS_GET_PRIORITY) }
}

pub fn set_priority(prio: u8) -> SysResult<()> {
    // SAFETY: Invoking `SYS_SET_PRIORITY(prio)`.
    decode_unit(unsafe { syscall1(SYS_SET_PRIORITY, prio as u64) })
}

/// إطلاق عملية جديدة من صورة `ELF`؛ يُرجع `(pid, legacy_boot_port_idx)`.
pub fn spawn_elf(elf: &[u8], args: Option<&SpawnArgs>) -> SysResult<(u64, u64)> {
    let mut port_out = u64::MAX;
    let args_ptr = args.map(|a| (a as *const SpawnArgs) as u64).unwrap_or(0);
    // SAFETY: `elf` and `port_out` point to valid user memory during synchronous `SYS_SPAWN`.
    let pid = decode_u64(unsafe {
        syscall4(
            SYS_SPAWN,
            elf.as_ptr() as u64,
            elf.len() as u64,
            args_ptr,
            (&mut port_out as *mut u64) as u64,
        )
    })?;
    if port_out == u64::MAX {
        return Err(errno::EIO);
    }
    Ok((pid, port_out))
}

/// حصد مهمة ابن منتهية والحصول على `(exit_code, exit_signal)`.
pub fn waitpid(pid: u64) -> SysResult<(u64, u8)> {
    // SAFETY: Invoking `SYS_WAITPID(pid)`.
    let packed = decode_u64(unsafe { syscall1(SYS_WAITPID, pid) })?;
    Ok((packed >> 8, (packed & 0xFF) as u8))
}

/// مدخل واحد داخل أرشيف `Q4RD`.
#[derive(Clone, Copy)]
pub struct Q4rdEntry<'a> {
    pub name: &'a [u8],
    pub data: &'a [u8],
}

/// قارئ أرشيف `Q4RD` صفريّ النسخ.
#[derive(Clone, Copy)]
pub struct Q4rdArchive<'a> {
    raw: &'a [u8],
    count: usize,
}

impl<'a> Q4rdArchive<'a> {
    pub fn from_slice(raw: &'a [u8]) -> Option<Self> {
        if raw.len() < Q4RD_HEADER_SIZE || raw[0..4] != Q4RD_MAGIC {
            return None;
        }
        let version = u32::from_le_bytes([raw[4], raw[5], raw[6], raw[7]]);
        let count = u32::from_le_bytes([raw[8], raw[9], raw[10], raw[11]]) as usize;
        let total_size = u32::from_le_bytes([raw[12], raw[13], raw[14], raw[15]]) as usize;
        if version != Q4RD_VERSION
            || count == 0
            || count > Q4RD_MAX_ENTRIES
            || total_size < Q4RD_HEADER_SIZE
            || total_size > raw.len()
        {
            return None;
        }
        Some(Self {
            raw: &raw[..total_size],
            count,
        })
    }

    /// فتح أرشيف `initramfs` المربوط في فضاء عنوان `init` عند `USER_INITRD_BASE`.
    ///
    /// # Safety
    /// يجب أن تكون المهمة الحالية `init` (PID 1) ولديها خريطة `initrd` الممنوحة من النواة بطول `initrd_size`.
    pub unsafe fn from_root_initrd(initrd_size: usize) -> Option<Self> {
        if initrd_size < Q4RD_HEADER_SIZE {
            return None;
        }
        // SAFETY: Kernel mapped read-only Q4RD archive at `[USER_INITRD_BASE..+initrd_size)`.
        let slice = unsafe { core::slice::from_raw_parts(USER_INITRD_BASE as *const u8, initrd_size) };
        Self::from_slice(slice)
    }

    pub fn count(&self) -> usize {
        self.count
    }

    pub const fn as_bytes(&self) -> &'a [u8] {
        self.raw
    }

    pub fn get(&self, idx: usize) -> Option<Q4rdEntry<'a>> {
        if idx >= self.count {
            return None;
        }
        let base = Q4RD_HEADER_SIZE + idx * Q4RD_ENTRY_SIZE;
        if base + Q4RD_ENTRY_SIZE > self.raw.len() {
            return None;
        }
        let name_field = &self.raw[base..base + 32];
        let name_len = name_field.iter().position(|&b| b == 0).unwrap_or(32);
        let off = u32::from_le_bytes([
            self.raw[base + 32],
            self.raw[base + 33],
            self.raw[base + 34],
            self.raw[base + 35],
        ]) as usize;
        let sz = u32::from_le_bytes([
            self.raw[base + 36],
            self.raw[base + 37],
            self.raw[base + 38],
            self.raw[base + 39],
        ]) as usize;
        if off <= self.raw.len() && sz <= self.raw.len() - off {
            Some(Q4rdEntry {
                name: &name_field[..name_len],
                data: &self.raw[off..off + sz],
            })
        } else {
            None
        }
    }

    pub fn find(&self, name: &[u8]) -> Option<&'a [u8]> {
        for i in 0..self.count {
            if let Some(entry) = self.get(i) {
                if entry.name == name {
                    return Some(entry.data);
                }
            }
        }
        None
    }
}
