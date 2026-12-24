// SPDX-License-Identifier: LicenseRef-Custom
// Copyright (c) 2026 Qtoom & Ameen. All rights reserved.

//! الرسم البياني الحي للخدمات (`ServiceGraph`) وتتبع أجيال التشغيل (`Epoch`) والواجهات (`0 unsafe`).

use alloc::vec::Vec;
use qet4_abi::errno;
use tamra_proto::dsd::MAX_DSD_IFACE;
use tamra_proto::{MAX_SERVICE_NAME, ServiceKind};

pub const MAX_GRAPH_NODES: usize = 64;

#[derive(Clone, Copy, Debug)]
pub struct RegisterNodeReq<'a> {
    pub session_id: u64,
    pub badge: u64,
    pub pid: u64,
    pub kind: ServiceKind,
    pub name: &'a [u8],
    pub iface: &'a [u8],
    pub flags: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NodeInfo {
    pub name: [u8; MAX_SERVICE_NAME],
    pub name_len: u8,
    pub iface: [u8; MAX_DSD_IFACE],
    pub iface_len: u8,
    pub kind: ServiceKind,
    pub epoch: u32,
    pub pid: u64,
    pub flags: u64,
    pub owner_session: u64,
    pub owner_badge: u64,
    pub alive: bool,
}

impl NodeInfo {
    pub fn name_bytes(&self) -> &[u8] {
        &self.name[..self.name_len as usize]
    }

    pub fn iface_bytes(&self) -> &[u8] {
        &self.iface[..self.iface_len as usize]
    }
}

pub struct GraphEngine {
    nodes: Vec<NodeInfo>,
}

impl GraphEngine {
    pub const fn new() -> Self {
        Self { nodes: Vec::new() }
    }

    pub fn active_count(&self) -> usize {
        self.nodes.iter().filter(|n| n.alive).count()
    }

    /// تسجيل أو تحديث عقدة خدمة؛ يرفع `epoch` تلقائياً كلما عادت الخدمة للعمل بعد توقف أو PID جديد.
    pub fn register_node(&mut self, req: RegisterNodeReq<'_>) -> Result<NodeInfo, i64> {
        if req.name.is_empty()
            || req.name.len() > MAX_SERVICE_NAME
            || req.iface.len() > MAX_DSD_IFACE
        {
            return Err(errno::EINVAL);
        }

        let mut ibuf = [0u8; MAX_DSD_IFACE];
        ibuf[..req.iface.len()].copy_from_slice(req.iface);

        if let Some(existing) = self.nodes.iter_mut().find(|n| n.name_bytes() == req.name) {
            if existing.alive
                && existing.owner_session != 0
                && existing.owner_session != req.session_id
            {
                return Err(errno::EEXIST);
            }
            if !existing.alive
                || existing.pid != req.pid
                || existing.owner_session != req.session_id
            {
                existing.epoch = existing.epoch.saturating_add(1).max(1);
            }
            existing.kind = req.kind;
            existing.pid = req.pid;
            existing.flags = req.flags;
            existing.iface = ibuf;
            existing.iface_len = req.iface.len() as u8;
            existing.owner_session = req.session_id;
            existing.owner_badge = req.badge;
            existing.alive = true;
            return Ok(*existing);
        }

        if self.nodes.len() >= MAX_GRAPH_NODES {
            if let Some(dead_idx) = self.nodes.iter().position(|n| !n.alive) {
                self.nodes.swap_remove(dead_idx);
            } else {
                return Err(errno::ENOSPC);
            }
        }

        let mut nbuf = [0u8; MAX_SERVICE_NAME];
        nbuf[..req.name.len()].copy_from_slice(req.name);
        let node = NodeInfo {
            name: nbuf,
            name_len: req.name.len() as u8,
            iface: ibuf,
            iface_len: req.iface.len() as u8,
            kind: req.kind,
            epoch: 1,
            pid: req.pid,
            flags: req.flags,
            owner_session: req.session_id,
            owner_badge: req.badge,
            alive: true,
        };
        self.nodes.push(node);
        Ok(node)
    }

    /// مزامنة عقدة نظامياً (مثلاً من دليل `init`) بدون ربطها بجلسة `DSD` محلية بعد.
    pub fn sync_external_node(
        &mut self,
        name: &[u8],
        kind: ServiceKind,
        pid: u64,
        ready: bool,
    ) -> Option<NodeInfo> {
        if name.is_empty() || name.len() > MAX_SERVICE_NAME {
            return None;
        }
        if let Some(n) = self.nodes.iter_mut().find(|n| n.name_bytes() == name) {
            if n.owner_session != 0 && n.alive {
                return None;
            }
            if ready && (!n.alive || n.pid != pid) {
                n.epoch = n.epoch.saturating_add(1).max(1);
                n.pid = pid;
                n.kind = kind;
                n.alive = true;
                return Some(*n);
            }
            if !ready && n.alive {
                n.alive = false;
                n.pid = 0;
                return Some(*n);
            }
            return None;
        }
        if !ready || self.nodes.len() >= MAX_GRAPH_NODES {
            return None;
        }
        let mut nbuf = [0u8; MAX_SERVICE_NAME];
        nbuf[..name.len()].copy_from_slice(name);
        let node = NodeInfo {
            name: nbuf,
            name_len: name.len() as u8,
            iface: [0; MAX_DSD_IFACE],
            iface_len: 0,
            kind,
            epoch: 1,
            pid,
            flags: 0,
            owner_session: 0,
            owner_badge: 0,
            alive: true,
        };
        self.nodes.push(node);
        Some(node)
    }

    pub fn find(&self, name: &[u8], iface: &[u8]) -> Option<&NodeInfo> {
        if !name.is_empty() {
            if let Some(n) = self.nodes.iter().find(|n| n.name_bytes() == name) {
                return Some(n);
            }
        }
        if !iface.is_empty() {
            return self
                .nodes
                .iter()
                .find(|n| n.alive && n.iface_bytes() == iface)
                .or_else(|| self.nodes.iter().find(|n| n.iface_bytes() == iface));
        }
        None
    }

    pub fn find_alive(&self, name: &[u8], iface: &[u8]) -> Option<&NodeInfo> {
        self.find(name, iface).filter(|n| n.alive)
    }

    pub fn node_owned_by_session(&self, session_id: u64) -> Option<&[u8]> {
        if session_id == 0 {
            return None;
        }
        self.nodes
            .iter()
            .find(|n| n.alive && n.owner_session == session_id)
            .map(|n| n.name_bytes())
    }

    /// وسم جميع العقد التي تملكها جلسة مغلقة كغير متصلة مع حفظ آخر `epoch`.
    pub fn mark_session_down(&mut self, session_id: u64) -> Vec<NodeInfo> {
        let mut downed = Vec::new();
        for n in self.nodes.iter_mut() {
            if n.alive && n.owner_session == session_id {
                n.alive = false;
                n.owner_session = 0;
                n.pid = 0;
                downed.push(*n);
            }
        }
        downed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn node_epoch_increments_across_restart_and_prevents_hijack() {
        let mut g = GraphEngine::new();
        let n1 = g
            .register_node(RegisterNodeReq {
                session_id: 1,
                badge: 0x434C_4900_0000_0065,
                pid: 4,
                kind: ServiceKind::Vfs,
                name: b"vfs",
                iface: b"tamra.vfs.v1",
                flags: 0x11,
            })
            .unwrap();
        assert_eq!(n1.epoch, 1);
        assert!(n1.alive);

        assert_eq!(
            g.register_node(RegisterNodeReq {
                session_id: 2,
                badge: 0x434C_4900_0000_0066,
                pid: 9,
                kind: ServiceKind::Vfs,
                name: b"vfs",
                iface: b"tamra.vfs.v1",
                flags: 0,
            }),
            Err(errno::EEXIST)
        );

        let down = g.mark_session_down(1);
        assert_eq!(down.len(), 1);
        assert!(!g.find(b"vfs", &[]).unwrap().alive);

        let n2 = g
            .register_node(RegisterNodeReq {
                session_id: 3,
                badge: 0x434C_4900_0000_0065,
                pid: 10,
                kind: ServiceKind::Vfs,
                name: b"vfs",
                iface: b"tamra.vfs.v1",
                flags: 0x11,
            })
            .unwrap();
        assert_eq!(n2.epoch, 2);
        assert_eq!(g.find_alive(&[], b"tamra.vfs.v1").unwrap().pid, 10);
    }
}
