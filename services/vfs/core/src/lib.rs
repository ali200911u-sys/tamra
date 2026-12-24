// SPDX-License-Identifier: LicenseRef-Custom
// Copyright (c) 2026 Qtoom & Ameen. All rights reserved.

//! # vfs_core — نواة نظام الملفات الافتراضي النقية لنظام «تمرة»
//!
//! حزمة `no_std` خالصة (`0 unsafe`, `0 syscalls`).

#![no_std]

pub mod fd;
pub mod mount;
pub mod path;
pub mod service;
pub mod traits;

pub use fd::{FdEntry, FdTable, MAX_OPEN_FDS};
pub use mount::{MAX_MOUNTS, MountTable};
pub use path::{normalize_path, split_parent_name};
pub use service::VfsCore;
pub use traits::{FileSystem, FsDirent, FsKind, FsStat};

#[cfg(test)]
mod tests {
    extern crate alloc;
    use super::*;
    use qet4_abi::errno;
    use tamra_proto::vfs::VFS_O_READ;

    #[test]
    fn path_normalization_blocks_traversal() {
        assert_eq!(normalize_path(b"/").unwrap(), b"/");
        assert_eq!(normalize_path(b"//a/./b/../c/").unwrap(), b"/a/c");
        assert_eq!(normalize_path(b"/../../../etc/passwd").unwrap(), b"/etc/passwd");
        assert_eq!(normalize_path(b"relative"), Err(errno::EINVAL));
        assert_eq!(normalize_path(b"/bad\0name"), Err(errno::EINVAL));
        assert_eq!(split_parent_name(b"/etc/hostname"), Some((b"/etc".as_slice(), b"hostname".as_slice())));
        assert_eq!(split_parent_name(b"/tmp"), Some((b"/".as_slice(), b"tmp".as_slice())));
    }

    #[test]
    fn mount_longest_prefix_and_fd_isolation() {
        let mut mt = MountTable::new();
        mt.mount(b"/", 0).unwrap();
        mt.mount(b"/initrd", 1).unwrap();
        assert_eq!(mt.resolve(b"/etc/hostname"), Some((0, b"/etc/hostname".as_slice())));
        assert_eq!(mt.resolve(b"/initrd"), Some((1, b"/".as_slice())));
        assert_eq!(mt.resolve(b"/initrd/display"), Some((1, b"/display".as_slice())));
        assert_eq!(mt.resolve(b"/initrd2/x"), Some((0, b"/initrd2/x".as_slice())));

        let mut fds = FdTable::new();
        let fd = fds.alloc(100, 0, 5, VFS_O_READ, 0).unwrap();
        assert_eq!(fds.get_owned(101, fd).unwrap_err(), errno::EACCES);
        assert_eq!(fds.close_owned(101, fd).unwrap_err(), errno::EACCES);
        assert!(fds.get_owned(100, fd).is_ok());
        assert_eq!(fds.close_all_for_badge(100), 1);
        assert_eq!(fds.count(), 0);
    }
}
