// SPDX-License-Identifier: LicenseRef-Custom
// Copyright (c) 2026 Qtoom & Ameen. All rights reserved.

//! تطبيق سمة [`FileSystem`] لنظام الملفات المؤقت في الذاكرة (`RamFs`).

extern crate alloc;

use alloc::vec::Vec;
use qet4_abi::errno;
use tamra_proto::vfs::{MAX_VFS_NAME, VFS_ERR_EISDIR, VFS_ERR_ENOTDIR, VFS_ERR_ENOTEMPTY};
use vfs_core::{FileSystem, FsDirent, FsKind, FsStat, split_parent_name};

use crate::node::{MAX_RAMFS_FILE_BYTES, MAX_RAMFS_NODES, RamNode};

pub struct RamFs {
    fs_id: u32,
    next_id: u32,
    nodes: Vec<RamNode>,
}

impl RamFs {
    pub fn new(fs_id: u32) -> Self {
        let mut nodes = Vec::new();
        nodes.push(RamNode::new_dir(1, 0o755));
        Self {
            fs_id,
            next_id: 2,
            nodes,
        }
    }

    fn find_node(&self, id: u32) -> Option<&RamNode> {
        self.nodes.iter().find(|n| n.id == id)
    }

    fn find_node_mut(&mut self, id: u32) -> Option<&mut RamNode> {
        self.nodes.iter_mut().find(|n| n.id == id)
    }

    fn resolve_id(&self, rel_path: &[u8]) -> Result<u32, i64> {
        if rel_path == b"/" {
            return Ok(1);
        }
        if !rel_path.starts_with(b"/") {
            return Err(errno::EINVAL);
        }
        let mut cur = 1u32;
        for seg in rel_path[1..].split(|&b| b == b'/') {
            if seg.is_empty() {
                continue;
            }
            let node = self.find_node(cur).ok_or(errno::ENOENT)?;
            if node.kind != FsKind::Dir {
                return Err(VFS_ERR_ENOTDIR);
            }
            cur = node.find_child(seg).ok_or(errno::ENOENT)?;
        }
        Ok(cur)
    }

    fn stat_of(&self, node: &RamNode) -> FsStat {
        FsStat {
            node_id: node.id,
            fs_id: self.fs_id,
            kind: node.kind,
            size: if node.kind == FsKind::File {
                node.data.len() as u64
            } else {
                node.children.len() as u64
            },
            mode: node.mode,
            read_only: false,
        }
    }

    fn create_child(&mut self, rel_path: &[u8], kind: FsKind) -> Result<FsStat, i64> {
        if self.nodes.len() >= MAX_RAMFS_NODES {
            return Err(errno::ENOSPC);
        }
        let (parent_path, name) = split_parent_name(rel_path).ok_or(errno::EINVAL)?;
        if name.is_empty() || name.len() > MAX_VFS_NAME {
            return Err(errno::EINVAL);
        }
        let parent_id = self.resolve_id(parent_path)?;
        {
            let parent = self.find_node(parent_id).ok_or(errno::ENOENT)?;
            if parent.kind != FsKind::Dir {
                return Err(VFS_ERR_ENOTDIR);
            }
            if parent.find_child(name).is_some() {
                return Err(errno::EEXIST);
            }
        }
        let id = self.next_id;
        self.next_id = self.next_id.wrapping_add(1).max(2);
        let node = match kind {
            FsKind::File => RamNode::new_file(id, 0o644),
            FsKind::Dir => RamNode::new_dir(id, 0o755),
        };
        let st = self.stat_of(&node);
        self.nodes.push(node);
        if let Some(parent) = self.find_node_mut(parent_id) {
            parent.children.push((name.to_vec(), id));
        }
        Ok(st)
    }

    /// بذر ملف جاهز بالمحتوى أثناء تهيئة الإقلاع (`vfs_main`).
    pub fn seed_file(&mut self, rel_path: &[u8], content: &[u8]) -> Result<(), i64> {
        let st = self.create_file(rel_path)?;
        let _ = self.write(st.node_id, 0, content)?;
        Ok(())
    }
}

impl FileSystem for RamFs {
    fn fs_id(&self) -> u32 {
        self.fs_id
    }

    fn read_only(&self) -> bool {
        false
    }

    fn stat(&self, rel_path: &[u8]) -> Result<FsStat, i64> {
        let id = self.resolve_id(rel_path)?;
        let node = self.find_node(id).ok_or(errno::ENOENT)?;
        Ok(self.stat_of(node))
    }

    fn node_size(&self, node_id: u32) -> Result<u64, i64> {
        let node = self.find_node(node_id).ok_or(errno::ENOENT)?;
        Ok(if node.kind == FsKind::File {
            node.data.len() as u64
        } else {
            node.children.len() as u64
        })
    }

    fn read(&self, node_id: u32, offset: u64, out: &mut [u8]) -> Result<usize, i64> {
        let node = self.find_node(node_id).ok_or(errno::ENOENT)?;
        if node.kind != FsKind::File {
            return Err(VFS_ERR_EISDIR);
        }
        let off = (offset as usize).min(node.data.len());
        let avail = node.data.len() - off;
        let n = avail.min(out.len());
        out[..n].copy_from_slice(&node.data[off..off + n]);
        Ok(n)
    }

    fn write(&mut self, node_id: u32, offset: u64, data: &[u8]) -> Result<usize, i64> {
        let node = self.find_node_mut(node_id).ok_or(errno::ENOENT)?;
        if node.kind != FsKind::File {
            return Err(VFS_ERR_EISDIR);
        }
        let off = offset as usize;
        let end = off.checked_add(data.len()).ok_or(errno::ERANGE)?;
        if end > MAX_RAMFS_FILE_BYTES {
            return Err(errno::ENOSPC);
        }
        if end > node.data.len() {
            node.data.resize(end, 0);
        }
        node.data[off..end].copy_from_slice(data);
        Ok(data.len())
    }

    fn truncate(&mut self, node_id: u32, new_len: u64) -> Result<(), i64> {
        let node = self.find_node_mut(node_id).ok_or(errno::ENOENT)?;
        if node.kind != FsKind::File {
            return Err(VFS_ERR_EISDIR);
        }
        let target = new_len as usize;
        if target > MAX_RAMFS_FILE_BYTES {
            return Err(errno::ENOSPC);
        }
        node.data.resize(target, 0);
        Ok(())
    }

    fn create_file(&mut self, rel_path: &[u8]) -> Result<FsStat, i64> {
        self.create_child(rel_path, FsKind::File)
    }

    fn mkdir(&mut self, rel_path: &[u8]) -> Result<FsStat, i64> {
        self.create_child(rel_path, FsKind::Dir)
    }

    fn unlink(&mut self, rel_path: &[u8]) -> Result<(), i64> {
        if rel_path == b"/" {
            return Err(errno::EBUSY);
        }
        let (parent_path, name) = split_parent_name(rel_path).ok_or(errno::EINVAL)?;
        let parent_id = self.resolve_id(parent_path)?;
        let target_id = {
            let parent = self.find_node(parent_id).ok_or(errno::ENOENT)?;
            if parent.kind != FsKind::Dir {
                return Err(VFS_ERR_ENOTDIR);
            }
            parent.find_child(name).ok_or(errno::ENOENT)?
        };
        {
            let target = self.find_node(target_id).ok_or(errno::ENOENT)?;
            if target.kind == FsKind::Dir && !target.children.is_empty() {
                return Err(VFS_ERR_ENOTEMPTY);
            }
        }
        if let Some(parent) = self.find_node_mut(parent_id) {
            if let Some(pos) = parent.children.iter().position(|(n, _)| n.as_slice() == name) {
                let _ = parent.children.remove(pos);
            }
        }
        if let Some(pos) = self.nodes.iter().position(|n| n.id == target_id) {
            let _ = self.nodes.swap_remove(pos);
        }
        Ok(())
    }

    fn readdir(&self, rel_path: &[u8], index: usize) -> Result<Option<FsDirent>, i64> {
        let dir_id = self.resolve_id(rel_path)?;
        let dir = self.find_node(dir_id).ok_or(errno::ENOENT)?;
        if dir.kind != FsKind::Dir {
            return Err(VFS_ERR_ENOTDIR);
        }
        let Some((name, child_id)) = dir.children.get(index) else {
            return Ok(None);
        };
        let child = self.find_node(*child_id).ok_or(errno::ENOENT)?;
        Ok(Some(FsDirent {
            name: name.clone(),
            kind: child.kind,
            size: if child.kind == FsKind::File {
                child.data.len() as u64
            } else {
                child.children.len() as u64
            },
        }))
    }

    fn node_count(&self) -> usize {
        self.nodes.len()
    }
}
