// SPDX-License-Identifier: LicenseRef-Custom
// Copyright (c) 2026 Qtoom & Ameen. All rights reserved.

//! عقد نظام الملفات الافتراضي (`vfs`) بين خادم `vfs` وبرامج نظام «تمرة».

use crate::MsgHeader;

pub const VFS_OP_OPEN: u16 = 0x201;
pub const VFS_OP_READ: u16 = 0x202;
pub const VFS_OP_WRITE: u16 = 0x203;
pub const VFS_OP_CLOSE: u16 = 0x204;
pub const VFS_OP_STAT: u16 = 0x205;
pub const VFS_OP_READDIR: u16 = 0x206;
pub const VFS_OP_MKDIR: u16 = 0x207;
pub const VFS_OP_UNLINK: u16 = 0x208;
pub const VFS_OP_SEEK: u16 = 0x209;

/// أعلام فتح الملفات (`VfsPathMsg::flags`)
pub const VFS_O_READ: u32 = 1 << 0;
pub const VFS_O_WRITE: u32 = 1 << 1;
pub const VFS_O_CREATE: u32 = 1 << 2;
pub const VFS_O_TRUNC: u32 = 1 << 3;
pub const VFS_O_APPEND: u32 = 1 << 4;

/// نوع العقدة داخل نظام الملفات
pub const VFS_KIND_FILE: u16 = 1;
pub const VFS_KIND_DIR: u16 = 2;

/// وضع التحريك داخل الملف (`VFS_OP_SEEK`)
pub const VFS_SEEK_SET: u32 = 0;
pub const VFS_SEEK_CUR: u32 = 1;
pub const VFS_SEEK_END: u32 = 2;

/// رموز أخطاء خاصة بنظام الملفات (خارج `qet4_abi` المجمّدة)
pub const VFS_ERR_ENOTDIR: i64 = -20;
pub const VFS_ERR_EISDIR: i64 = -21;
pub const VFS_ERR_EROFS: i64 = -30;
pub const VFS_ERR_ENOTEMPTY: i64 = -39;

pub const MAX_VFS_PATH: usize = 128;
pub const MAX_VFS_NAME: usize = 48;
/// الحد الأقصى للبيانات الخام في طلب قراءة/كتابة IPC واحد (يبقى ضمن `4096 B`)
pub const MAX_VFS_IO_CHUNK: usize = 3840;

/// طلب عمليات المسار: `OPEN`, `STAT`, `MKDIR`, `UNLINK`, `READDIR` (حيث `flags` = `index`) (`152` بايت)
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VfsPathMsg {
    pub hdr: MsgHeader,
    pub flags: u32,
    pub path_len: u16,
    pub _pad: u16,
    pub path: [u8; MAX_VFS_PATH],
}

impl VfsPathMsg {
    pub fn new(op: u16, flags: u32, path: &[u8]) -> Option<Self> {
        if path.is_empty() || path.len() > MAX_VFS_PATH {
            return None;
        }
        let mut buf = [0u8; MAX_VFS_PATH];
        buf[..path.len()].copy_from_slice(path);
        Some(Self {
            hdr: MsgHeader::new(op, 0),
            flags,
            path_len: path.len() as u16,
            _pad: 0,
            path: buf,
        })
    }

    pub fn path_bytes(&self) -> &[u8] {
        let n = (self.path_len as usize).min(MAX_VFS_PATH);
        &self.path[..n]
    }
}

/// ترويسة عمليات المقابض: `READ`, `WRITE`, `CLOSE`, `SEEK` (`40` بايت)
/// وفي `VFS_OP_WRITE` يتبع هذه الترويسة مباشرةً `len` بايت من البيانات.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VfsFdMsg {
    pub hdr: MsgHeader,
    pub fd: u32,
    pub flags: u32,
    pub offset: u64,
    pub len: u32,
    pub aux: u32,
}

impl VfsFdMsg {
    pub const fn new(op: u16, fd: u32, flags: u32, offset: u64, len: u32) -> Self {
        Self {
            hdr: MsgHeader::new(op, 0),
            fd,
            flags,
            offset,
            len,
            aux: 0,
        }
    }

    pub const fn with_status(op: u16, fd: u32, status: i64) -> Self {
        Self {
            hdr: MsgHeader::new(op, status),
            fd,
            flags: 0,
            offset: 0,
            len: 0,
            aux: 0,
        }
    }
}

/// بيانات وصفية لملف أو مجلد من `VFS_OP_STAT` (`40` بايت)
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VfsStatMsg {
    pub hdr: MsgHeader,
    pub size: u64,
    pub kind: u16,
    pub read_only: u8,
    pub _pad: u8,
    pub fs_id: u32,
    pub mode: u32,
    pub node_id: u32,
}

impl VfsStatMsg {
    pub const fn empty(status: i64) -> Self {
        Self {
            hdr: MsgHeader::new(VFS_OP_STAT, status),
            size: 0,
            kind: 0,
            read_only: 0,
            _pad: 0,
            fs_id: 0,
            mode: 0,
            node_id: 0,
        }
    }
}

/// مدخل واحد داخل مجلد من `VFS_OP_READDIR` (`80` بايت)
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VfsDirentMsg {
    pub hdr: MsgHeader,
    pub size: u64,
    pub index: u32,
    pub kind: u8,
    pub name_len: u8,
    pub _pad: [u8; 2],
    pub name: [u8; MAX_VFS_NAME],
}

impl VfsDirentMsg {
    pub const fn empty(status: i64) -> Self {
        Self {
            hdr: MsgHeader::new(VFS_OP_READDIR, status),
            size: 0,
            index: 0,
            kind: 0,
            name_len: 0,
            _pad: [0; 2],
            name: [0; MAX_VFS_NAME],
        }
    }

    pub fn name_bytes(&self) -> &[u8] {
        let n = (self.name_len as usize).min(MAX_VFS_NAME);
        &self.name[..n]
    }
}

const _: () = {
    assert!(core::mem::size_of::<VfsPathMsg>() == 152);
    assert!(core::mem::size_of::<VfsFdMsg>() == 40);
    assert!(core::mem::size_of::<VfsStatMsg>() == 40);
    assert!(core::mem::size_of::<VfsDirentMsg>() == 80);
};
