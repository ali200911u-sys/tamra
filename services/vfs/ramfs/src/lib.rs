// SPDX-License-Identifier: LicenseRef-Custom
// Copyright (c) 2026 Qtoom & Ameen. All rights reserved.

//! # vfs_ramfs — نظام الملفات المؤقت في الذاكرة لنظام «تمرة»
//!
//! حزمة `no_std` خالصة (`0 unsafe`, `0 syscalls`).

#![no_std]

pub mod fs;
pub mod node;

pub use fs::RamFs;
pub use node::{MAX_RAMFS_FILE_BYTES, MAX_RAMFS_NODES, RamNode};

#[cfg(test)]
mod tests {
    extern crate alloc;
    use super::*;
    use alloc::boxed::Box;
    use tamra_proto::vfs::{
        VFS_ERR_ENOTEMPTY, VFS_O_APPEND, VFS_O_CREATE, VFS_O_READ, VFS_O_TRUNC, VFS_O_WRITE,
        VFS_SEEK_END,
    };
    use vfs_core::{FileSystem, FsKind, VfsCore};

    #[test]
    fn ramfs_crud_seek_and_nonempty_dir_guard() {
        let mut vfs = VfsCore::new();
        let mut ram = RamFs::new(1);
        ram.mkdir(b"/etc").unwrap();
        ram.seed_file(b"/etc/hostname", b"tamra").unwrap();
        ram.mkdir(b"/tmp").unwrap();
        vfs.mount(b"/", Box::new(ram)).unwrap();

        let st = vfs.stat(b"/etc/hostname").unwrap();
        assert_eq!(st.kind, FsKind::File);
        assert_eq!(st.size, 5);

        let fd = vfs
            .open(100, b"/tmp/note.txt", VFS_O_READ | VFS_O_WRITE | VFS_O_CREATE)
            .unwrap();
        assert_eq!(vfs.write(100, fd, None, b"hello ").unwrap(), 6);
        assert_eq!(vfs.seek(100, fd, VFS_SEEK_END, 0).unwrap(), 6);
        assert_eq!(vfs.write(100, fd, None, b"tamra").unwrap(), 5);
        vfs.close(100, fd).unwrap();

        let fd2 = vfs.open(100, b"/tmp/note.txt", VFS_O_READ | VFS_O_APPEND).unwrap();
        let mut buf = [0u8; 32];
        let n = vfs.read(100, fd2, Some(0), &mut buf).unwrap();
        assert_eq!(&buf[..n], b"hello tamra");
        vfs.close(100, fd2).unwrap();

        // Non-empty /tmp cannot be unlinked.
        assert_eq!(vfs.unlink(b"/tmp"), Err(VFS_ERR_ENOTEMPTY));
        // Truncate shrinks file cleanly to 0.
        let fd3 = vfs.open(100, b"/tmp/note.txt", VFS_O_WRITE | VFS_O_TRUNC).unwrap();
        assert_eq!(vfs.stat(b"/tmp/note.txt").unwrap().size, 0);
        vfs.close(100, fd3).unwrap();
        vfs.unlink(b"/tmp/note.txt").unwrap();
        vfs.unlink(b"/tmp").unwrap();
    }
}
