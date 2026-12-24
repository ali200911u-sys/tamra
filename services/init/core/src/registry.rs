// SPDX-License-Identifier: LicenseRef-Custom
// Copyright (c) 2026 Qtoom & Ameen. All rights reserved.

//! جدول تسجيل الخدمات العامة واكتشافها وتنظيفها عند خروج المالك.

extern crate alloc;

use alloc::vec::Vec;
use qet4_abi::errno;
use tamra_proto::{MAX_SERVICE_NAME, ServiceKind};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PublishedService {
    pub name: [u8; MAX_SERVICE_NAME],
    pub name_len: u8,
    pub kind: ServiceKind,
    pub owner_pid: u64,
    pub client_ep_cap: u64,
    pub ready: bool,
}

impl PublishedService {
    pub fn name_bytes(&self) -> &[u8] {
        &self.name[..self.name_len as usize]
    }
}

pub struct RegistryTable {
    entries: Vec<PublishedService>,
}

impl RegistryTable {
    pub const fn new() -> Self {
        Self {
            entries: Vec::new(),
        }
    }

    pub fn register(
        &mut self,
        name: &[u8],
        kind: ServiceKind,
        owner_pid: u64,
        client_ep_cap: u64,
    ) -> Result<(), i64> {
        if name.is_empty() || name.len() > MAX_SERVICE_NAME || owner_pid == 0 {
            return Err(errno::EINVAL);
        }
        if self.entries.iter().any(|s| s.name_bytes() == name) {
            return Err(errno::EEXIST);
        }
        let mut buf = [0u8; MAX_SERVICE_NAME];
        buf[..name.len()].copy_from_slice(name);
        self.entries.push(PublishedService {
            name: buf,
            name_len: name.len() as u8,
            kind,
            owner_pid,
            client_ep_cap,
            ready: false,
        });
        Ok(())
    }

    pub fn mark_ready(&mut self, owner_pid: u64, name: &[u8]) -> Result<(), i64> {
        let Some(svc) = self.entries.iter_mut().find(|s| s.name_bytes() == name) else {
            return Err(errno::ENOENT);
        };
        if svc.owner_pid != owner_pid {
            return Err(errno::EACCES);
        }
        svc.ready = true;
        Ok(())
    }

    pub fn find(&self, name: &[u8]) -> Option<&PublishedService> {
        self.entries.iter().find(|s| s.name_bytes() == name)
    }

    pub fn find_by_pid(&self, owner_pid: u64) -> Option<&PublishedService> {
        self.entries.iter().find(|s| s.owner_pid == owner_pid)
    }

    pub fn count(&self) -> usize {
        self.entries.len()
    }

    pub fn get(&self, idx: usize) -> Option<&PublishedService> {
        self.entries.get(idx)
    }

    pub fn remove_by_pid(&mut self, owner_pid: u64) -> Vec<u64> {
        let mut caps = Vec::new();
        let mut idx = 0usize;
        while idx < self.entries.len() {
            if self.entries[idx].owner_pid == owner_pid {
                let removed = self.entries.swap_remove(idx);
                caps.push(removed.client_ep_cap);
            } else {
                idx += 1;
            }
        }
        caps
    }
}
