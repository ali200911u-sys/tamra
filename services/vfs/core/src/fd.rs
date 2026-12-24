// SPDX-License-Identifier: LicenseRef-Custom
// Copyright (c) 2026 Qtoom & Ameen. All rights reserved.

//! جدول مقابض الملفات المعزول حسب شارة العميل (`owner_badge`).

extern crate alloc;

use alloc::vec::Vec;
use qet4_abi::errno;

pub const MAX_OPEN_FDS: usize = 128;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FdEntry {
    pub fd: u32,
    pub owner_badge: u64,
    pub fs_idx: usize,
    pub node_id: u32,
    pub offset: u64,
    pub flags: u32,
}

pub struct FdTable {
    next_fd: u32,
    entries: Vec<FdEntry>,
}

impl FdTable {
    pub const fn new() -> Self {
        Self {
            next_fd: 1,
            entries: Vec::new(),
        }
    }

    pub fn count(&self) -> usize {
        self.entries.len()
    }

    pub fn alloc(
        &mut self,
        owner_badge: u64,
        fs_idx: usize,
        node_id: u32,
        flags: u32,
        initial_offset: u64,
    ) -> Result<u32, i64> {
        if self.entries.len() >= MAX_OPEN_FDS {
            return Err(errno::ENOSPC);
        }
        let fd = self.next_fd;
        self.next_fd = self.next_fd.wrapping_add(1).max(1);
        self.entries.push(FdEntry {
            fd,
            owner_badge,
            fs_idx,
            node_id,
            offset: initial_offset,
            flags,
        });
        Ok(fd)
    }

    pub fn get_owned(&self, owner_badge: u64, fd: u32) -> Result<&FdEntry, i64> {
        let Some(ent) = self.entries.iter().find(|e| e.fd == fd) else {
            return Err(errno::EBADF);
        };
        if ent.owner_badge != owner_badge {
            return Err(errno::EACCES);
        }
        Ok(ent)
    }

    pub fn get_owned_mut(&mut self, owner_badge: u64, fd: u32) -> Result<&mut FdEntry, i64> {
        let Some(ent) = self.entries.iter_mut().find(|e| e.fd == fd) else {
            return Err(errno::EBADF);
        };
        if ent.owner_badge != owner_badge {
            return Err(errno::EACCES);
        }
        Ok(ent)
    }

    pub fn close_owned(&mut self, owner_badge: u64, fd: u32) -> Result<FdEntry, i64> {
        let Some(idx) = self.entries.iter().position(|e| e.fd == fd) else {
            return Err(errno::EBADF);
        };
        if self.entries[idx].owner_badge != owner_badge {
            return Err(errno::EACCES);
        }
        Ok(self.entries.swap_remove(idx))
    }

    pub fn close_all_for_badge(&mut self, owner_badge: u64) -> usize {
        let before = self.entries.len();
        self.entries.retain(|e| e.owner_badge != owner_badge);
        before - self.entries.len()
    }
}

impl Default for FdTable {
    fn default() -> Self {
        Self::new()
    }
}
