// SPDX-License-Identifier: LicenseRef-Custom
// Copyright (c) 2026 Qtoom & Ameen. All rights reserved.

//! آلة حالة مدير الخدمات (`SupervisorCore`) — إدارة دورة الحياة والصلاحيات دون أي اعتماد على العتاد.

extern crate alloc;

use alloc::vec::Vec;
use qet4_abi::errno;
use tamra_proto::{
    ActivationMode, BADGE_ADMIN_PREFIX, BADGE_CLIENT_PREFIX, MAX_SERVICE_NAME, REG_OP_LIST_COUNT,
    REG_OP_LIST_GET, REG_OP_LOOKUP, REG_OP_MANAGED_COUNT, REG_OP_MANAGED_GET, REG_OP_PING,
    REG_OP_READY, REG_OP_REGISTER, REG_OP_RESTART, REG_OP_START, REG_OP_STOP, RegistryNameMsg,
    RegistryReplyMsg, RegistryStatusMsg, RestartPolicy, ServiceKind, ServiceState,
};

use crate::policy::{CrashTracker, RestartDecision, has_admin_flag};
use crate::registry::RegistryTable;

/// توصيف خدمة مُدارة داخل `init`
#[derive(Clone, Copy)]
pub struct ServiceSpec {
    pub name: [u8; MAX_SERVICE_NAME],
    pub name_len: u8,
    pub kind: ServiceKind,
    pub flags: u64,
    pub restart_policy: RestartPolicy,
    pub activation_mode: ActivationMode,
}

impl ServiceSpec {
    pub fn name_bytes(&self) -> &[u8] {
        &self.name[..self.name_len as usize]
    }
}

#[derive(Clone)]
pub struct ManagedService {
    pub spec: ServiceSpec,
    pub state: ServiceState,
    pub pid: u64,
    pub badge: u64,
    pub tracker: CrashTracker,
    pub manual_stop: bool,
    pub pending_restart: bool,
}

impl ManagedService {
    pub fn name_bytes(&self) -> &[u8] {
        self.spec.name_bytes()
    }
}

/// إجراءات ملموسة تصدرها آلة الحالة لينفّذها غلاف `services/init` عبر نداءات النواة
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SupervisorAction {
    SpawnService {
        spec_idx: usize,
        kind: ServiceKind,
        flags: u64,
        badge: u64,
        attempt: u32,
    },
    SendShutdown {
        ep_cap_slot: u64,
        pid: u64,
    },
    CloseCap {
        cap_slot: u64,
    },
}

/// نتيجة طلب البحث `REG_OP_LOOKUP` مع دعم الإيقاظ التلقائي لخدمات `OnDemand`
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LookupOutcome {
    Found {
        cap_slot: u64,
        mint_badge: u64,
        rep: RegistryReplyMsg,
    },
    Activate {
        actions: Vec<SupervisorAction>,
        rep: RegistryReplyMsg,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExitOutcome {
    pub name: [u8; MAX_SERVICE_NAME],
    pub name_len: u8,
    pub kind: ServiceKind,
    pub new_state: ServiceState,
    pub attempt: u32,
}

impl ExitOutcome {
    pub fn name_bytes(&self) -> &[u8] {
        &self.name[..self.name_len as usize]
    }
}

pub struct SupervisorCore {
    next_badge: u64,
    managed: Vec<ManagedService>,
    registry: RegistryTable,
}

impl SupervisorCore {
    pub const fn new() -> Self {
        Self {
            next_badge: 100,
            managed: Vec::new(),
            registry: RegistryTable::new(),
        }
    }

    pub fn add_service(
        &mut self,
        name: &[u8],
        kind: ServiceKind,
        flags: u64,
        restart_policy: RestartPolicy,
    ) -> Result<usize, i64> {
        self.add_service_with_mode(name, kind, flags, restart_policy, ActivationMode::Eager)
    }

    pub fn add_service_with_mode(
        &mut self,
        name: &[u8],
        kind: ServiceKind,
        flags: u64,
        restart_policy: RestartPolicy,
        activation_mode: ActivationMode,
    ) -> Result<usize, i64> {
        if name.is_empty() || name.len() > MAX_SERVICE_NAME {
            return Err(errno::EINVAL);
        }
        if self.managed.iter().any(|m| m.name_bytes() == name) {
            return Err(errno::EEXIST);
        }
        let mut buf = [0u8; MAX_SERVICE_NAME];
        buf[..name.len()].copy_from_slice(name);
        let badge = self.next_badge;
        self.next_badge += 1;

        let idx = self.managed.len();
        self.managed.push(ManagedService {
            spec: ServiceSpec {
                name: buf,
                name_len: name.len() as u8,
                kind,
                flags,
                restart_policy,
                activation_mode,
            },
            state: ServiceState::Stopped,
            pid: 0,
            badge,
            tracker: CrashTracker::new(),
            manual_stop: false,
            pending_restart: false,
        });
        Ok(idx)
    }

    pub fn spec_name(&self, idx: usize) -> Option<&[u8]> {
        self.managed.get(idx).map(|m| m.name_bytes())
    }

    pub fn count_managed(&self) -> usize {
        self.managed.len()
    }

    pub fn count_published(&self) -> usize {
        self.registry.count()
    }

    /// إعداد إجراءات الإطلاق المبدئية للخدمات الفورية (`Eager`) فقط عند الإقلاع
    pub fn prepare_boot_spawns(&mut self, now_ns: u64) -> Vec<SupervisorAction> {
        let mut out = Vec::with_capacity(self.managed.len());
        for idx in 0..self.managed.len() {
            if self.managed[idx].spec.activation_mode != ActivationMode::Eager {
                continue;
            }
            if let Some(act) = self.prepare_spawn_idx(idx, 0, now_ns) {
                out.push(act);
            }
        }
        out
    }

    fn prepare_spawn_idx(
        &mut self,
        idx: usize,
        attempt: u32,
        now_ns: u64,
    ) -> Option<SupervisorAction> {
        let m = self.managed.get_mut(idx)?;
        m.state = ServiceState::Starting;
        m.manual_stop = false;
        m.pending_restart = false;
        m.pid = 0;
        m.tracker.record_start(now_ns);
        Some(SupervisorAction::SpawnService {
            spec_idx: idx,
            kind: m.spec.kind,
            flags: m.spec.flags,
            badge: m.badge,
            attempt,
        })
    }

    pub fn mark_spawned(&mut self, spec_idx: usize, pid: u64) {
        if let Some(m) = self.managed.get_mut(spec_idx) {
            m.pid = pid;
            m.state = ServiceState::Running;
        }
    }

    pub fn mark_spawn_failed(&mut self, spec_idx: usize) {
        if let Some(m) = self.managed.get_mut(spec_idx) {
            m.pid = 0;
            m.state = ServiceState::Failed;
        }
    }

    fn find_by_badge(&self, badge: u64) -> Option<&ManagedService> {
        self.managed.iter().find(|m| m.badge == badge)
    }

    fn find_by_name_idx(&self, name: &[u8]) -> Option<usize> {
        self.managed.iter().position(|m| m.name_bytes() == name)
    }

    pub fn can_read_initrd_shm(&self, badge: u64) -> bool {
        self.find_by_badge(badge)
            .map(|m| (m.spec.flags & tamra_proto::BOOT_FLAG_SHM_RO) != 0)
            .unwrap_or(false)
    }

    pub fn handle_ping(&self, badge: u64, sender_pid: u64) -> RegistryReplyMsg {
        let mut rep = RegistryReplyMsg::empty(REG_OP_PING, 0);
        rep.pid = sender_pid;
        rep.badge = badge;
        rep.count_or_extra = self.registry.count() as u64;
        if let Some(child) = self.find_by_badge(badge) {
            let len = child.spec.name_len as usize;
            rep.name[..len].copy_from_slice(&child.spec.name[..len]);
        }
        rep
    }

    pub fn handle_register(
        &mut self,
        badge: u64,
        sender_pid: u64,
        req: &RegistryNameMsg,
        cap_opt: Option<u64>,
    ) -> (RegistryReplyMsg, Option<u64>) {
        let Some(ep_cap) = cap_opt else {
            return (RegistryReplyMsg::empty(REG_OP_REGISTER, errno::EBADF), None);
        };
        let Some(kind) = ServiceKind::from_u16(req.kind) else {
            return (RegistryReplyMsg::empty(REG_OP_REGISTER, errno::EINVAL), Some(ep_cap));
        };
        let name = req.name_bytes();
        if let Err(code) = self.registry.register(name, kind, sender_pid, ep_cap) {
            return (RegistryReplyMsg::empty(REG_OP_REGISTER, code), Some(ep_cap));
        }

        let mut rep = RegistryReplyMsg::empty(REG_OP_REGISTER, 0);
        rep.pid = sender_pid;
        rep.badge = badge;
        (rep, None)
    }

    pub fn handle_ready(&mut self, sender_pid: u64, req: &RegistryNameMsg) -> RegistryReplyMsg {
        match self.registry.mark_ready(sender_pid, req.name_bytes()) {
            Ok(()) => {
                if let Some(m) = self.managed.iter_mut().find(|m| m.pid == sender_pid) {
                    m.state = ServiceState::Ready;
                }
                let mut rep = RegistryReplyMsg::empty(REG_OP_READY, 0);
                rep.pid = sender_pid;
                rep
            }
            Err(code) => RegistryReplyMsg::empty(REG_OP_READY, code),
        }
    }

    pub fn handle_lookup(
        &mut self,
        caller_badge: u64,
        req: &RegistryNameMsg,
        now_ns: u64,
    ) -> Result<LookupOutcome, RegistryReplyMsg> {
        let name = req.name_bytes();
        let is_admin = self
            .find_by_badge(caller_badge)
            .map(|m| has_admin_flag(m.spec.flags))
            .unwrap_or(false);
        let prefix = if is_admin {
            BADGE_ADMIN_PREFIX
        } else {
            BADGE_CLIENT_PREFIX
        };

        if let Some(svc) = self.registry.find(name) {
            let mint_badge = prefix | (caller_badge & 0xFFFF_FFFF);
            let mut rep = RegistryReplyMsg::empty(REG_OP_LOOKUP, 0);
            rep.pid = svc.owner_pid;
            rep.badge = mint_badge;
            rep.name[..svc.name_len as usize].copy_from_slice(svc.name_bytes());
            return Ok(LookupOutcome::Found {
                cap_slot: svc.client_ep_cap,
                mint_badge,
                rep,
            });
        }

        if let Some(idx) = self.find_by_name_idx(name) {
            let (mode, state, attempt) = {
                let m = &self.managed[idx];
                (m.spec.activation_mode, m.state, m.tracker.total_restarts)
            };
            if mode == ActivationMode::OnDemand {
                if state == ServiceState::Stopped {
                    if let Some(act) = self.prepare_spawn_idx(idx, attempt, now_ns) {
                        return Ok(LookupOutcome::Activate {
                            actions: alloc::vec![act],
                            rep: RegistryReplyMsg::empty(REG_OP_LOOKUP, errno::EAGAIN),
                        });
                    }
                } else if state == ServiceState::Starting || state == ServiceState::Running {
                    return Err(RegistryReplyMsg::empty(REG_OP_LOOKUP, errno::EAGAIN));
                }
            }
        }

        Err(RegistryReplyMsg::empty(REG_OP_LOOKUP, errno::ENOENT))
    }

    pub fn handle_list_count(&self) -> RegistryReplyMsg {
        let mut rep = RegistryReplyMsg::empty(REG_OP_LIST_COUNT, 0);
        rep.count_or_extra = self.registry.count() as u64;
        rep
    }

    pub fn handle_list_get(&self, idx: usize) -> RegistryReplyMsg {
        let mut rep = RegistryReplyMsg::empty(REG_OP_LIST_GET, 0);
        if let Some(svc) = self.registry.get(idx) {
            rep.pid = svc.owner_pid;
            rep.count_or_extra = svc.kind as u64;
            rep.name[..svc.name_len as usize].copy_from_slice(svc.name_bytes());
        } else {
            rep.hdr.status = errno::ENOENT;
        }
        rep
    }

    pub fn handle_managed_count(&self) -> RegistryReplyMsg {
        let mut rep = RegistryReplyMsg::empty(REG_OP_MANAGED_COUNT, 0);
        rep.count_or_extra = self.managed.len() as u64;
        rep
    }

    pub fn handle_managed_get(&self, idx: usize, now_ns: u64) -> RegistryStatusMsg {
        if idx >= self.managed.len() {
            let mut rep = RegistryStatusMsg::empty(errno::ENOENT);
            rep.hdr.op = REG_OP_MANAGED_GET;
            return rep;
        }
        self.status_for_idx(REG_OP_MANAGED_GET, idx, now_ns)
    }

    pub fn handle_status(&self, req: &RegistryNameMsg, now_ns: u64) -> RegistryStatusMsg {
        let Some(idx) = self.find_by_name_idx(req.name_bytes()) else {
            return RegistryStatusMsg::empty(errno::ENOENT);
        };
        self.status_for_idx(tamra_proto::REG_OP_STATUS, idx, now_ns)
    }

    fn status_for_idx(&self, op: u16, idx: usize, now_ns: u64) -> RegistryStatusMsg {
        let m = &self.managed[idx];
        let published = self.registry.find(m.name_bytes()).is_some()
            || (m.pid != 0 && self.registry.find_by_pid(m.pid).is_some());
        let uptime_ns = if m.pid != 0 && m.tracker.last_start_ns != 0 {
            now_ns.saturating_sub(m.tracker.last_start_ns)
        } else {
            0
        };
        let mut rep = RegistryStatusMsg::empty(0);
        rep.hdr.op = op;
        rep.pid = m.pid;
        rep.restarts = m.tracker.total_restarts;
        rep.kind = m.spec.kind as u16;
        rep.state = m.state as u8;
        rep.restart_policy = m.spec.restart_policy as u8;
        rep.name_len = m.spec.name_len;
        rep.published = u8::from(published);
        rep.activation_mode = m.spec.activation_mode as u8;
        rep.uptime_ns = uptime_ns;
        rep.name[..m.spec.name_len as usize].copy_from_slice(m.name_bytes());
        rep
    }

    pub fn handle_control(
        &mut self,
        caller_badge: u64,
        op: u16,
        req: &RegistryNameMsg,
        now_ns: u64,
    ) -> Result<(Vec<SupervisorAction>, RegistryReplyMsg), RegistryReplyMsg> {
        let is_admin = self
            .find_by_badge(caller_badge)
            .map(|m| has_admin_flag(m.spec.flags))
            .unwrap_or(false);
        if !is_admin {
            return Err(RegistryReplyMsg::empty(op, errno::EACCES));
        }

        let Some(idx) = self.find_by_name_idx(req.name_bytes()) else {
            return Err(RegistryReplyMsg::empty(op, errno::ENOENT));
        };

        let mut actions = Vec::new();
        match op {
            REG_OP_START => {
                let st = self.managed[idx].state;
                if st != ServiceState::Stopped && st != ServiceState::Failed {
                    return Err(RegistryReplyMsg::empty(op, errno::EBUSY));
                }
                self.managed[idx].tracker.reset();
                let attempt = self.managed[idx].tracker.total_restarts;
                if let Some(act) = self.prepare_spawn_idx(idx, attempt, now_ns) {
                    actions.push(act);
                }
            }
            REG_OP_STOP => {
                let pid = self.managed[idx].pid;
                if pid == 0 {
                    return Err(RegistryReplyMsg::empty(op, errno::ENOENT));
                }
                self.managed[idx].manual_stop = true;
                self.managed[idx].pending_restart = false;
                if let Some(pub_svc) = self.registry.find_by_pid(pid) {
                    actions.push(SupervisorAction::SendShutdown {
                        ep_cap_slot: pub_svc.client_ep_cap,
                        pid,
                    });
                } else {
                    return Err(RegistryReplyMsg::empty(op, errno::ENOTSUP));
                }
            }
            REG_OP_RESTART => {
                let st = self.managed[idx].state;
                if st == ServiceState::Stopped || st == ServiceState::Failed {
                    self.managed[idx].tracker.reset();
                    let attempt = self.managed[idx].tracker.total_restarts;
                    if let Some(act) = self.prepare_spawn_idx(idx, attempt, now_ns) {
                        actions.push(act);
                    }
                } else {
                    let pid = self.managed[idx].pid;
                    self.managed[idx].manual_stop = false;
                    self.managed[idx].pending_restart = true;
                    if let Some(pub_svc) = self.registry.find_by_pid(pid) {
                        actions.push(SupervisorAction::SendShutdown {
                            ep_cap_slot: pub_svc.client_ep_cap,
                            pid,
                        });
                    } else {
                        return Err(RegistryReplyMsg::empty(op, errno::ENOTSUP));
                    }
                }
            }
            _ => return Err(RegistryReplyMsg::empty(op, errno::ENOSYS)),
        }

        let mut rep = RegistryReplyMsg::empty(op, 0);
        rep.pid = self.managed[idx].pid;
        Ok((actions, rep))
    }

    pub fn on_process_exit(
        &mut self,
        pid: u64,
        exit_code: u64,
        now_ns: u64,
    ) -> (Vec<SupervisorAction>, Option<ExitOutcome>) {
        let mut actions = Vec::new();
        for cap_slot in self.registry.remove_by_pid(pid) {
            actions.push(SupervisorAction::CloseCap { cap_slot });
        }

        let Some(idx) = self.managed.iter().position(|m| m.pid == pid) else {
            return (actions, None);
        };

        let (policy, manual_stop, pending_restart) = {
            let m = &mut self.managed[idx];
            m.pid = 0;
            (m.spec.restart_policy, m.manual_stop, m.pending_restart)
        };

        let decision = self.managed[idx].tracker.evaluate_exit(
            policy,
            exit_code,
            manual_stop,
            pending_restart,
            now_ns,
        );

        let mut attempt_out = 0u32;
        match decision {
            RestartDecision::Stop => {
                self.managed[idx].state = ServiceState::Stopped;
                self.managed[idx].manual_stop = false;
                self.managed[idx].pending_restart = false;
            }
            RestartDecision::MarkFailed => {
                self.managed[idx].state = ServiceState::Failed;
                self.managed[idx].manual_stop = false;
                self.managed[idx].pending_restart = false;
            }
            RestartDecision::Restart { attempt } => {
                attempt_out = attempt;
                if let Some(act) = self.prepare_spawn_idx(idx, attempt, now_ns) {
                    actions.push(act);
                }
            }
        }

        let m = &self.managed[idx];
        let outcome = ExitOutcome {
            name: m.spec.name,
            name_len: m.spec.name_len,
            kind: m.spec.kind,
            new_state: m.state,
            attempt: attempt_out,
        };
        (actions, Some(outcome))
    }
}
