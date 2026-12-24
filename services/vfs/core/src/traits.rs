// SPDX-License-Identifier: LicenseRef-Custom
// Copyright (c) 2026 Qtoom & Ameen. All rights reserved.

//! السمة الموحّدة [`FileSystem`] التي تطبقها جميع أنظمة الملفات (`ramfs`, `q4rd`, ولاحقاً `fat32`/`ext4`).

extern crate alloc;

use alloc::vec::Vec;
use tamra_proto::vfs::{VFS_KIND_DIR, VFS_KIND_FILE};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FsKind {
    File,
    Dir,
}

impl FsKind {
    pub const fn to_proto_u16(self) -> u16 {
        match self {
            Self::File => VFS_KIND_FILE,
            Self::Dir => VFS_KIND_DIR,
        }
    }

    pub const fn to_proto_u8(self) -> u8 {
        self.to_proto_u16() as u8
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FsStat {
    pub node_id: u32,
    pub fs_id: u32,
    pub kind: FsKind,
    pub size: u64,
    pub mode: u32,
    pub read_only: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FsDirent {
    pub name: Vec<u8>,
    pub kind: FsKind,
    pub size: u64,
}

pub trait FileSystem {
    fn fs_id(&self) -> u32;
    fn read_only(&self) -> bool;
    fn stat(&self, rel_path: &[u8]) -> Result<FsStat, i64>;
    fn node_size(&self, node_id: u32) -> Result<u64, i64>;
    fn read(&self, node_id: u32, offset: u64, out: &mut [u8]) -> Result<usize, i64>;
    fn write(&mut self, node_id: u32, offset: u64, data: &[u8]) -> Result<usize, i64>;
    fn truncate(&mut self, node_id: u32, new_len: u64) -> Result<(), i64>;
    fn create_file(&mut self, rel_path: &[u8]) -> Result<FsStat, i64>;
    fn mkdir(&mut self, rel_path: &[u8]) -> Result<FsStat, i64>;
    fn unlink(&mut self, rel_path: &[u8]) -> Result<(), i64>;
    fn readdir(&self, rel_path: &[u8], index: usize) -> Result<Option<FsDirent>, i64>;
    fn node_count(&self) -> usize;
}
