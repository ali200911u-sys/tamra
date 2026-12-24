// SPDX-License-Identifier: LicenseRef-Custom
// Copyright (c) 2026 Qtoom & Ameen. All rights reserved.

//! # vfs_q4rd — قارئ أرشيف الإقلاع `Q4RD` للقراءة فقط فوق [`FileSystem`]
//!
//! حزمة `no_std` خالصة (`0 unsafe`, `0 syscalls`). تقبل أي مخزن ينفّذ `AsRef<[u8]>`
//! لتعمل صفريّة النسخ فوق `ShmRegion` في نظام تمرة أو فوق `Vec<u8>` في اختبارات Linux.

#![no_std]

extern crate alloc;

use alloc::vec::Vec;
use qet4_abi::errno;
use qet4_abi::syscall::{
    Q4RD_ENTRY_SIZE, Q4RD_HEADER_SIZE, Q4RD_MAGIC, Q4RD_MAX_ENTRIES, Q4RD_VERSION,
};
use tamra_proto::vfs::{VFS_ERR_EISDIR, VFS_ERR_ENOTDIR, VFS_ERR_EROFS};
use vfs_core::{FileSystem, FsDirent, FsKind, FsStat};

struct Q4rdMeta {
    name: Vec<u8>,
    off: usize,
    size: usize,
}

pub struct Q4rdFs<B: AsRef<[u8]>> {
    fs_id: u32,
    backing: B,
    entries: Vec<Q4rdMeta>,
}

impl<B: AsRef<[u8]>> Q4rdFs<B> {
    pub fn from_backing(fs_id: u32, backing: B) -> Option<Self> {
        let raw = backing.as_ref();
        if raw.len() < Q4RD_HEADER_SIZE || raw[0..4] != Q4RD_MAGIC {
            return None;
        }
        let version = u32::from_le_bytes([raw[4], raw[5], raw[6], raw[7]]);
        let count = u32::from_le_bytes([raw[8], raw[9], raw[10], raw[11]]) as usize;
        let total = u32::from_le_bytes([raw[12], raw[13], raw[14], raw[15]]) as usize;
        if version != Q4RD_VERSION
            || count == 0
            || count > Q4RD_MAX_ENTRIES
            || total < Q4RD_HEADER_SIZE
            || total > raw.len()
            || Q4RD_HEADER_SIZE + count * Q4RD_ENTRY_SIZE > total
        {
            return None;
        }

        let mut entries = Vec::with_capacity(count);
        for i in 0..count {
            let base = Q4RD_HEADER_SIZE + i * Q4RD_ENTRY_SIZE;
            let name_field = &raw[base..base + 32];
            let name_len = name_field.iter().position(|&b| b == 0).unwrap_or(32);
            let off = u32::from_le_bytes([
                raw[base + 32],
                raw[base + 33],
                raw[base + 34],
                raw[base + 35],
            ]) as usize;
            let size = u32::from_le_bytes([
                raw[base + 36],
                raw[base + 37],
                raw[base + 38],
                raw[base + 39],
            ]) as usize;
            if name_len == 0 || off > total || size > total - off {
                return None;
            }
            entries.push(Q4rdMeta {
                name: name_field[..name_len].to_vec(),
                off,
                size,
            });
        }

        Some(Self {
            fs_id,
            backing,
            entries,
        })
    }

    fn find_entry(&self, name: &[u8]) -> Option<(usize, &Q4rdMeta)> {
        self.entries
            .iter()
            .enumerate()
            .find(|(_, e)| e.name.as_slice() == name)
    }
}

impl<B: AsRef<[u8]>> FileSystem for Q4rdFs<B> {
    fn fs_id(&self) -> u32 {
        self.fs_id
    }

    fn read_only(&self) -> bool {
        true
    }

    fn stat(&self, rel_path: &[u8]) -> Result<FsStat, i64> {
        if rel_path == b"/" {
            return Ok(FsStat {
                node_id: 1,
                fs_id: self.fs_id,
                kind: FsKind::Dir,
                size: self.entries.len() as u64,
                mode: 0o555,
                read_only: true,
            });
        }
        if !rel_path.starts_with(b"/") {
            return Err(errno::EINVAL);
        }
        let name = &rel_path[1..];
        if name.contains(&b'/') {
            return Err(errno::ENOENT);
        }
        let (idx, ent) = self.find_entry(name).ok_or(errno::ENOENT)?;
        Ok(FsStat {
            node_id: (idx as u32) + 2,
            fs_id: self.fs_id,
            kind: FsKind::File,
            size: ent.size as u64,
            mode: 0o444,
            read_only: true,
        })
    }

    fn node_size(&self, node_id: u32) -> Result<u64, i64> {
        if node_id == 1 {
            return Ok(self.entries.len() as u64);
        }
        let ent = self.entries.get((node_id.checked_sub(2).ok_or(errno::ENOENT)?) as usize).ok_or(errno::ENOENT)?;
        Ok(ent.size as u64)
    }

    fn read(&self, node_id: u32, offset: u64, out: &mut [u8]) -> Result<usize, i64> {
        if node_id == 1 {
            return Err(VFS_ERR_EISDIR);
        }
        let ent = self
            .entries
            .get((node_id.checked_sub(2).ok_or(errno::ENOENT)?) as usize)
            .ok_or(errno::ENOENT)?;
        let off = (offset as usize).min(ent.size);
        let n = (ent.size - off).min(out.len());
        let src = &self.backing.as_ref()[ent.off + off..ent.off + off + n];
        out[..n].copy_from_slice(src);
        Ok(n)
    }

    fn write(&mut self, _node_id: u32, _offset: u64, _data: &[u8]) -> Result<usize, i64> {
        Err(VFS_ERR_EROFS)
    }

    fn truncate(&mut self, _node_id: u32, _new_len: u64) -> Result<(), i64> {
        Err(VFS_ERR_EROFS)
    }

    fn create_file(&mut self, _rel_path: &[u8]) -> Result<FsStat, i64> {
        Err(VFS_ERR_EROFS)
    }

    fn mkdir(&mut self, _rel_path: &[u8]) -> Result<FsStat, i64> {
        Err(VFS_ERR_EROFS)
    }

    fn unlink(&mut self, _rel_path: &[u8]) -> Result<(), i64> {
        Err(VFS_ERR_EROFS)
    }

    fn readdir(&self, rel_path: &[u8], index: usize) -> Result<Option<FsDirent>, i64> {
        if rel_path != b"/" {
            if self.stat(rel_path).is_ok() {
                return Err(VFS_ERR_ENOTDIR);
            }
            return Err(errno::ENOENT);
        }
        let Some(ent) = self.entries.get(index) else {
            return Ok(None);
        };
        Ok(Some(FsDirent {
            name: ent.name.clone(),
            kind: FsKind::File,
            size: ent.size as u64,
        }))
    }

    fn node_count(&self) -> usize {
        1 + self.entries.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::boxed::Box;
    use alloc::vec;
    use tamra_proto::vfs::{VFS_O_READ, VFS_O_WRITE};
    use vfs_core::VfsCore;

    #[test]
    fn q4rd_mounts_read_only_and_rejects_writes() {
        let payload = b"QET4_HELLO";
        let off = Q4RD_HEADER_SIZE + Q4RD_ENTRY_SIZE;
        let total = off + payload.len();
        let mut raw = vec![0u8; total];
        raw[0..4].copy_from_slice(&Q4RD_MAGIC);
        raw[4..8].copy_from_slice(&Q4RD_VERSION.to_le_bytes());
        raw[8..12].copy_from_slice(&1u32.to_le_bytes());
        raw[12..16].copy_from_slice(&(total as u32).to_le_bytes());
        let eb = Q4RD_HEADER_SIZE;
        raw[eb..eb + 4].copy_from_slice(b"test");
        raw[eb + 32..eb + 36].copy_from_slice(&(off as u32).to_le_bytes());
        raw[eb + 36..eb + 40].copy_from_slice(&(payload.len() as u32).to_le_bytes());
        raw[off..total].copy_from_slice(payload);

        let fs = Q4rdFs::from_backing(2, raw).unwrap();
        let mut vfs = VfsCore::new();
        vfs.mount(b"/initrd", Box::new(fs)).unwrap();

        assert_eq!(vfs.readdir(b"/initrd", 0).unwrap().unwrap().name, b"test");
        assert_eq!(vfs.open(1, b"/initrd/test", VFS_O_WRITE), Err(VFS_ERR_EROFS));
        let fd = vfs.open(1, b"/initrd/test", VFS_O_READ).unwrap();
        let mut out = [0u8; 16];
        let n = vfs.read(1, fd, None, &mut out).unwrap();
        assert_eq!(&out[..n], payload);
    }
}
