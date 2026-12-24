// SPDX-License-Identifier: LicenseRef-Custom
// Copyright (c) 2026 Qtoom & Ameen. All rights reserved.

//! عقد نظام الملفات المؤقت (`RamFs`) في الذاكرة (`0 unsafe`).

extern crate alloc;

use alloc::vec::Vec;
use vfs_core::FsKind;

pub const MAX_RAMFS_FILE_BYTES: usize = 256 * 1024;
pub const MAX_RAMFS_NODES: usize = 256;

pub struct RamNode {
    pub id: u32,
    pub kind: FsKind,
    pub mode: u32,
    pub data: Vec<u8>,
    pub children: Vec<(Vec<u8>, u32)>,
}

impl RamNode {
    pub fn new_dir(id: u32, mode: u32) -> Self {
        Self {
            id,
            kind: FsKind::Dir,
            mode,
            data: Vec::new(),
            children: Vec::new(),
        }
    }

    pub fn new_file(id: u32, mode: u32) -> Self {
        Self {
            id,
            kind: FsKind::File,
            mode,
            data: Vec::new(),
            children: Vec::new(),
        }
    }

    pub fn find_child(&self, name: &[u8]) -> Option<u32> {
        self.children
            .iter()
            .find(|(n, _)| n.as_slice() == name)
            .map(|(_, id)| *id)
    }
}
