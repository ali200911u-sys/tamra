// SPDX-License-Identifier: LicenseRef-Custom
// Copyright (c) 2026 Qtoom & Ameen. All rights reserved.

//! مجمّع الانتظار متعدد المصادر (`Waitset` — `Endpoint` / `IRQ` / `ProcessExit` / `Signal`).

use qet4_abi::errno;
use qet4_abi::syscall::{
    SYS_WAITSET_CREATE, SYS_WAITSET_CTL, SYS_WAITSET_WAIT, UserWaitEvent, WAIT_KIND_ENDPOINT,
    WAIT_KIND_IRQ, WAIT_KIND_PROCESS, WAIT_KIND_SIGNAL, WAITSET_CTL_ADD, WAITSET_CTL_DEL,
};

use crate::syscall::{decode_u64, decode_unit, syscall1, syscall4, syscall6, SysResult};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Waitset {
    id: u64,
}

impl Waitset {
    pub fn create() -> SysResult<Self> {
        // SAFETY: Creating kernel Waitset multiplexer for current task.
        let id = decode_u64(unsafe { syscall1(SYS_WAITSET_CREATE, 0) })?;
        Ok(Self { id })
    }

    pub const fn id(&self) -> u64 {
        self.id
    }

    fn ctl(&self, op: u64, kind: u64, target_or_cap: u64, user_key: u64) -> SysResult<()> {
        // SAFETY: Registering or detaching Waitset watch source on valid `self.id`.
        decode_unit(unsafe {
            syscall6(SYS_WAITSET_CTL, self.id, op, kind, target_or_cap, user_key, 0)
        })
    }

    pub fn add_endpoint(&self, ep_cap_slot: u64, key: u64) -> SysResult<()> {
        self.ctl(WAITSET_CTL_ADD, WAIT_KIND_ENDPOINT, ep_cap_slot, key)
    }

    pub fn del_endpoint(&self, ep_cap_slot: u64) -> SysResult<()> {
        self.ctl(WAITSET_CTL_DEL, WAIT_KIND_ENDPOINT, ep_cap_slot, 0)
    }

    pub fn add_irq(&self, irq: u64, key: u64) -> SysResult<()> {
        self.ctl(WAITSET_CTL_ADD, WAIT_KIND_IRQ, irq, key)
    }

    pub fn del_irq(&self, irq: u64) -> SysResult<()> {
        self.ctl(WAITSET_CTL_DEL, WAIT_KIND_IRQ, irq, 0)
    }

    pub fn add_process(&self, pid: u64, key: u64) -> SysResult<()> {
        self.ctl(WAITSET_CTL_ADD, WAIT_KIND_PROCESS, pid, key)
    }

    pub fn del_process(&self, pid: u64) -> SysResult<()> {
        self.ctl(WAITSET_CTL_DEL, WAIT_KIND_PROCESS, pid, 0)
    }

    pub fn add_signal(&self, mask: u64, key: u64) -> SysResult<()> {
        self.ctl(WAITSET_CTL_ADD, WAIT_KIND_SIGNAL, mask, key)
    }

    pub fn del_signal(&self, mask: u64) -> SysResult<()> {
        self.ctl(WAITSET_CTL_DEL, WAIT_KIND_SIGNAL, mask, 0)
    }

    pub fn wait(&self, events: &mut [UserWaitEvent], timeout_ns: u64) -> SysResult<usize> {
        if events.is_empty() {
            return Err(errno::EINVAL);
        }
        // SAFETY: `events` points to initialized writable array of `UserWaitEvent`.
        let n = decode_u64(unsafe {
            syscall4(
                SYS_WAITSET_WAIT,
                self.id,
                events.as_mut_ptr() as u64,
                events.len() as u64,
                timeout_ns,
            )
        })?;
        Ok(n as usize)
    }
}
