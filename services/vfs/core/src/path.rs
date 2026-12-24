// SPDX-License-Identifier: LicenseRef-Custom
// Copyright (c) 2026 Qtoom & Ameen. All rights reserved.

//! تطبيع وتحليل المسارات المطلقة ومنع اجتياز الجذر (`..`) دون `unsafe`.

extern crate alloc;

use alloc::vec::Vec;
use qet4_abi::errno;
use tamra_proto::vfs::MAX_VFS_PATH;

/// تطبيع مسار مطلق (يزيل `//` و`.` ويفك `..` داخل الجذر دون السماح بالهروب منه).
pub fn normalize_path(raw: &[u8]) -> Result<Vec<u8>, i64> {
    if raw.is_empty() || raw[0] != b'/' || raw.contains(&0) {
        return Err(errno::EINVAL);
    }

    let mut segs: Vec<&[u8]> = Vec::new();
    for part in raw.split(|&b| b == b'/') {
        if part.is_empty() || part == b"." {
            continue;
        }
        if part == b".." {
            let _ = segs.pop();
            continue;
        }
        segs.push(part);
    }

    if segs.is_empty() {
        return Ok(alloc::vec![b'/']);
    }

    let mut out = Vec::with_capacity(raw.len());
    for seg in segs {
        out.push(b'/');
        out.extend_from_slice(seg);
    }
    if out.len() > MAX_VFS_PATH {
        return Err(errno::EINVAL);
    }
    Ok(out)
}

/// تقسيم مسار مطلق مطبّع (ليس `/`) إلى `(المجلد الأب، اسم المدخل)`.
pub fn split_parent_name(norm_path: &[u8]) -> Option<(&[u8], &[u8])> {
    if norm_path.len() <= 1 || norm_path[0] != b'/' {
        return None;
    }
    let pos = norm_path.iter().rposition(|&b| b == b'/')?;
    let parent = if pos == 0 { b"/" as &[u8] } else { &norm_path[..pos] };
    let name = &norm_path[pos + 1..];
    if name.is_empty() {
        return None;
    }
    Some((parent, name))
}
