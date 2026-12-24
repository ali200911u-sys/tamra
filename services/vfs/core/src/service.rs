// SPDX-License-Identifier: LicenseRef-Custom
// Copyright (c) 2026 Qtoom & Ameen. All rights reserved.

//! محرك نظام الملفات الافتراضي (`VfsCore`) الجامع لنقاط الربط والمقابض والأنظمة المركّبة.

extern crate alloc;

use alloc::boxed::Box;
use alloc::vec::Vec;
use qet4_abi::errno;
use tamra_proto::vfs::{
    VFS_ERR_EISDIR, VFS_ERR_EROFS, VFS_O_APPEND, VFS_O_CREATE, VFS_O_READ, VFS_O_TRUNC,
    VFS_O_WRITE, VFS_SEEK_CUR, VFS_SEEK_END, VFS_SEEK_SET,
};

use crate::fd::FdTable;
use crate::mount::MountTable;
use crate::path::normalize_path;
use crate::traits::{FileSystem, FsDirent, FsKind, FsStat};

pub struct VfsCore {
    mounts: MountTable,
    systems: Vec<Box<dyn FileSystem>>,
    fds: FdTable,
}

impl VfsCore {
    pub const fn new() -> Self {
        Self {
            mounts: MountTable::new(),
            systems: Vec::new(),
            fds: FdTable::new(),
        }
    }

    pub fn mount(&mut self, prefix: &[u8], fs: Box<dyn FileSystem>) -> Result<(), i64> {
        let norm = normalize_path(prefix)?;
        let idx = self.systems.len();
        self.mounts.mount(&norm, idx)?;
        self.systems.push(fs);
        Ok(())
    }

    pub fn mount_count(&self) -> usize {
        self.mounts.count()
    }

    pub fn open_fds(&self) -> usize {
        self.fds.count()
    }

    pub fn total_nodes(&self) -> usize {
        self.systems.iter().map(|s| s.node_count()).sum()
    }

    pub fn stat(&self, path: &[u8]) -> Result<FsStat, i64> {
        let norm = normalize_path(path)?;
        let (fs_idx, rel) = self.mounts.resolve(&norm).ok_or(errno::ENOENT)?;
        self.systems[fs_idx].stat(rel)
    }

    pub fn readdir(&self, path: &[u8], index: usize) -> Result<Option<FsDirent>, i64> {
        let norm = normalize_path(path)?;
        let (fs_idx, rel) = self.mounts.resolve(&norm).ok_or(errno::ENOENT)?;
        self.systems[fs_idx].readdir(rel, index)
    }

    pub fn mkdir(&mut self, path: &[u8]) -> Result<FsStat, i64> {
        let norm = normalize_path(path)?;
        let (fs_idx, rel) = self.mounts.resolve(&norm).ok_or(errno::ENOENT)?;
        if self.systems[fs_idx].read_only() {
            return Err(VFS_ERR_EROFS);
        }
        self.systems[fs_idx].mkdir(rel)
    }

    pub fn unlink(&mut self, path: &[u8]) -> Result<(), i64> {
        let norm = normalize_path(path)?;
        let (fs_idx, rel) = self.mounts.resolve(&norm).ok_or(errno::ENOENT)?;
        if self.systems[fs_idx].read_only() {
            return Err(VFS_ERR_EROFS);
        }
        self.systems[fs_idx].unlink(rel)
    }

    pub fn open(&mut self, owner_badge: u64, path: &[u8], flags: u32) -> Result<u32, i64> {
        let norm = normalize_path(path)?;
        let (fs_idx, rel) = self.mounts.resolve(&norm).ok_or(errno::ENOENT)?;
        let want_write = (flags & (VFS_O_WRITE | VFS_O_CREATE | VFS_O_TRUNC | VFS_O_APPEND)) != 0;
        if want_write && self.systems[fs_idx].read_only() {
            return Err(VFS_ERR_EROFS);
        }

        let stat = match self.systems[fs_idx].stat(rel) {
            Ok(s) => s,
            Err(code) if code == errno::ENOENT && (flags & VFS_O_CREATE) != 0 => {
                self.systems[fs_idx].create_file(rel)?
            }
            Err(e) => return Err(e),
        };
        if stat.kind == FsKind::Dir && want_write {
            return Err(VFS_ERR_EISDIR);
        }

        let mut init_off = 0u64;
        let eff_flags = if (flags & (VFS_O_READ | VFS_O_WRITE)) == 0 {
            flags | VFS_O_READ
        } else {
            flags
        };
        if stat.kind == FsKind::File && (flags & VFS_O_TRUNC) != 0 {
            self.systems[fs_idx].truncate(stat.node_id, 0)?;
        } else if stat.kind == FsKind::File && (flags & VFS_O_APPEND) != 0 {
            init_off = stat.size;
        }
        self.fds
            .alloc(owner_badge, fs_idx, stat.node_id, eff_flags, init_off)
    }

    pub fn read(
        &mut self,
        owner_badge: u64,
        fd: u32,
        explicit_off: Option<u64>,
        out: &mut [u8],
    ) -> Result<usize, i64> {
        let (fs_idx, node_id, off, flags) = {
            let e = self.fds.get_owned(owner_badge, fd)?;
            (e.fs_idx, e.node_id, explicit_off.unwrap_or(e.offset), e.flags)
        };
        if (flags & VFS_O_READ) == 0 {
            return Err(errno::EACCES);
        }
        let n = self.systems[fs_idx].read(node_id, off, out)?;
        if explicit_off.is_none() {
            if let Ok(e) = self.fds.get_owned_mut(owner_badge, fd) {
                e.offset = off.saturating_add(n as u64);
            }
        }
        Ok(n)
    }

    pub fn write(
        &mut self,
        owner_badge: u64,
        fd: u32,
        explicit_off: Option<u64>,
        data: &[u8],
    ) -> Result<usize, i64> {
        let (fs_idx, node_id, cur_off, flags) = {
            let e = self.fds.get_owned(owner_badge, fd)?;
            (e.fs_idx, e.node_id, e.offset, e.flags)
        };
        if (flags & VFS_O_WRITE) == 0 {
            return Err(errno::EACCES);
        }
        if self.systems[fs_idx].read_only() {
            return Err(VFS_ERR_EROFS);
        }
        let off = explicit_off.unwrap_or(cur_off);
        let n = self.systems[fs_idx].write(node_id, off, data)?;
        if explicit_off.is_none() {
            if let Ok(e) = self.fds.get_owned_mut(owner_badge, fd) {
                e.offset = off.saturating_add(n as u64);
            }
        }
        Ok(n)
    }

    pub fn seek(&mut self, owner_badge: u64, fd: u32, whence: u32, delta: i64) -> Result<u64, i64> {
        let (fs_idx, node_id, cur_off) = {
            let e = self.fds.get_owned(owner_badge, fd)?;
            (e.fs_idx, e.node_id, e.offset)
        };
        let base: i128 = match whence {
            VFS_SEEK_SET => 0,
            VFS_SEEK_CUR => cur_off as i128,
            VFS_SEEK_END => self.systems[fs_idx].node_size(node_id)? as i128,
            _ => return Err(errno::EINVAL),
        };
        let target = base + delta as i128;
        if target < 0 {
            return Err(errno::EINVAL);
        }
        let new_off = target as u64;
        self.fds.get_owned_mut(owner_badge, fd)?.offset = new_off;
        Ok(new_off)
    }

    pub fn close(&mut self, owner_badge: u64, fd: u32) -> Result<(), i64> {
        let _ = self.fds.close_owned(owner_badge, fd)?;
        Ok(())
    }

    pub fn close_by_badge(&mut self, owner_badge: u64) -> usize {
        self.fds.close_all_for_badge(owner_badge)
    }
}

impl Default for VfsCore {
    fn default() -> Self {
        Self::new()
    }
}
