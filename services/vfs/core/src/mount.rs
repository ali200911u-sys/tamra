// SPDX-License-Identifier: LicenseRef-Custom
// Copyright (c) 2026 Qtoom & Ameen. All rights reserved.

//! جدول نقاط الربط (`MountTable`) مع مطابقة أطول بادئة (`longest-prefix match`).

extern crate alloc;

use alloc::vec::Vec;
use qet4_abi::errno;

pub const MAX_MOUNTS: usize = 16;

struct MountEntry {
    prefix: Vec<u8>,
    fs_idx: usize,
}

pub struct MountTable {
    entries: Vec<MountEntry>,
}

impl MountTable {
    pub const fn new() -> Self {
        Self {
            entries: Vec::new(),
        }
    }

    pub fn mount(&mut self, prefix: &[u8], fs_idx: usize) -> Result<(), i64> {
        if self.entries.len() >= MAX_MOUNTS {
            return Err(errno::ENOSPC);
        }
        if prefix.is_empty() || prefix[0] != b'/' {
            return Err(errno::EINVAL);
        }
        if self.entries.iter().any(|e| e.prefix.as_slice() == prefix) {
            return Err(errno::EBUSY);
        }
        self.entries.push(MountEntry {
            prefix: prefix.to_vec(),
            fs_idx,
        });
        Ok(())
    }

    pub fn count(&self) -> usize {
        self.entries.len()
    }

    /// إيجاد أطول نقطة ربط مطابقة لمسار مطبّع وإرجاع `(fs_idx, المسار النسبي)`.
    pub fn resolve<'a>(&self, norm_path: &'a [u8]) -> Option<(usize, &'a [u8])> {
        let mut best: Option<(usize, usize)> = None; // (entry_idx, prefix_len)
        for (idx, ent) in self.entries.iter().enumerate() {
            let p = ent.prefix.as_slice();
            let matched = if p == b"/" {
                norm_path.starts_with(b"/")
            } else {
                norm_path == p
                    || (norm_path.starts_with(p) && norm_path.get(p.len()) == Some(&b'/'))
            };
            if matched {
                match best {
                    None => best = Some((idx, p.len())),
                    Some((_, blen)) if p.len() > blen => best = Some((idx, p.len())),
                    _ => {}
                }
            }
        }
        let (eidx, plen) = best?;
        let ent = &self.entries[eidx];
        let rel = if ent.prefix.as_slice() == b"/" {
            norm_path
        } else if norm_path.len() == plen {
            b"/" as &[u8]
        } else {
            &norm_path[plen..]
        };
        Some((ent.fs_idx, rel))
    }
}

impl Default for MountTable {
    fn default() -> Self {
        Self::new()
    }
}
