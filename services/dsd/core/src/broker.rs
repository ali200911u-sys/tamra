// SPDX-License-Identifier: LicenseRef-Custom
// Copyright (c) 2026 Qtoom & Ameen. All rights reserved.

//! محرك حافلة المواضيع، الذاكرة المحتفظ بها (`Retained`)، طوابير الضغط الخلفي، وحواجز `DSD_OP_AWAIT` (`0 unsafe`).

use alloc::collections::VecDeque;
use alloc::vec::Vec;
use qet4_abi::errno;
use tamra_proto::dsd::{
    DSD_FLAG_RETAINED, DSD_OP_POLL_EVENT, DSD_OVERFLOW_DROP_OLDEST, DSD_OVERFLOW_FAIL_FULL,
    DSD_OVERFLOW_KEEP_LATEST, DSD_SUB_RETAINED, DsdAwaitMsg, DsdEventMsg, MAX_AWAIT_TARGETS,
    MAX_DSD_TOPIC,
};
use tamra_proto::{MAX_SERVICE_NAME, ServiceKind};

use crate::acl::{can_publish, can_subscribe};
use crate::graph::{GraphEngine, NodeInfo};
use crate::topic::{fnv1a_64, is_valid_topic, topic_matches};

pub const MAX_SESSIONS: usize = 64;
pub const MAX_SUBS_PER_SESSION: usize = 16;
pub const MAX_SUB_QUEUE: usize = 32;
pub const MAX_RETAINED_TOPICS: usize = 64;
pub const MAX_AWAITERS: usize = 32;

#[derive(Clone, Debug)]
struct Subscription {
    id: u32,
    pattern: [u8; MAX_DSD_TOPIC],
    pattern_len: u8,
    overflow_policy: u8,
}

impl Subscription {
    fn pattern_bytes(&self) -> &[u8] {
        &self.pattern[..self.pattern_len as usize]
    }
}

#[derive(Clone)]
pub struct SessionState {
    pub session_id: u64,
    pub badge: u64,
    pub pid: u64,
    pub kind: ServiceKind,
    subs: Vec<Subscription>,
    queue: VecDeque<DsdEventMsg>,
    next_sub_id: u32,
    pub dropped_events: u64,
}

impl SessionState {
    pub fn queue_len(&self) -> usize {
        self.queue.len()
    }
}

#[derive(Clone)]
struct RetainedEntry {
    topic_hash: u64,
    event: DsdEventMsg,
}

#[derive(Clone)]
pub struct AwaitBarrier {
    pub session_id: u64,
    pub reply_token: u64,
    pub count: u8,
    pub names: [[u8; MAX_SERVICE_NAME]; MAX_AWAIT_TARGETS],
}

impl AwaitBarrier {
    fn is_satisfied(&self, graph: &GraphEngine) -> Option<u32> {
        let n = (self.count as usize).min(MAX_AWAIT_TARGETS);
        if n == 0 {
            return None;
        }
        let mut epoch_sum: u32 = 0;
        for slot in &self.names[..n] {
            let len = slot.iter().position(|&b| b == 0).unwrap_or(MAX_SERVICE_NAME);
            if len == 0 {
                return None;
            }
            let node = graph.find_alive(&slot[..len], &[])?;
            epoch_sum = epoch_sum.wrapping_add(node.epoch);
        }
        Some(epoch_sum)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SessionDisconnectOutcome {
    pub session_id: u64,
    pub downed_nodes: Vec<NodeInfo>,
    pub dropped_await_tokens: Vec<u64>,
}

pub struct BrokerEngine {
    next_session_id: u64,
    next_seq: u64,
    sessions: Vec<SessionState>,
    retained: Vec<RetainedEntry>,
    awaiters: Vec<AwaitBarrier>,
}

impl BrokerEngine {
    pub const fn new() -> Self {
        Self {
            next_session_id: 1,
            next_seq: 1,
            sessions: Vec::new(),
            retained: Vec::new(),
            awaiters: Vec::new(),
        }
    }

    pub fn session_count(&self) -> usize {
        self.sessions.len()
    }

    pub fn retained_count(&self) -> usize {
        self.retained.len()
    }

    pub fn has_awaiters(&self) -> bool {
        !self.awaiters.is_empty()
    }

    pub fn open_session(&mut self, badge: u64, pid: u64, kind: ServiceKind) -> Result<u64, i64> {
        if self.sessions.len() >= MAX_SESSIONS {
            return Err(errno::ENOSPC);
        }
        let sid = self.next_session_id;
        self.next_session_id = self.next_session_id.wrapping_add(1).max(1);
        self.sessions.push(SessionState {
            session_id: sid,
            badge,
            pid,
            kind,
            subs: Vec::new(),
            queue: VecDeque::new(),
            next_sub_id: 1,
            dropped_events: 0,
        });
        Ok(sid)
    }

    pub fn find_session(&self, session_id: u64) -> Option<&SessionState> {
        self.sessions.iter().find(|s| s.session_id == session_id)
    }

    pub fn close_session(
        &mut self,
        session_id: u64,
        graph: &mut GraphEngine,
    ) -> Option<SessionDisconnectOutcome> {
        let pos = self.sessions.iter().position(|s| s.session_id == session_id)?;
        let _ = self.sessions.swap_remove(pos);

        let mut dropped_await_tokens = Vec::new();
        let mut idx = 0usize;
        while idx < self.awaiters.len() {
            if self.awaiters[idx].session_id == session_id {
                let aw = self.awaiters.swap_remove(idx);
                dropped_await_tokens.push(aw.reply_token);
            } else {
                idx += 1;
            }
        }

        let downed_nodes = graph.mark_session_down(session_id);
        Some(SessionDisconnectOutcome {
            session_id,
            downed_nodes,
            dropped_await_tokens,
        })
    }

    pub fn subscribe(
        &mut self,
        session_id: u64,
        pattern: &[u8],
        flags: u32,
        overflow_policy: u8,
    ) -> Result<(u32, u32, bool), i64> {
        if !is_valid_topic(pattern, true) || overflow_policy > DSD_OVERFLOW_FAIL_FULL {
            return Err(errno::EINVAL);
        }
        let s_idx = self
            .sessions
            .iter()
            .position(|s| s.session_id == session_id)
            .ok_or(errno::EBADF)?;

        let badge = self.sessions[s_idx].badge;
        if !can_subscribe(badge, pattern) {
            return Err(errno::EACCES);
        }

        if let Some(existing) = self.sessions[s_idx]
            .subs
            .iter()
            .find(|sub| sub.pattern_bytes() == pattern)
        {
            return Ok((existing.id, 0, false));
        }

        if self.sessions[s_idx].subs.len() >= MAX_SUBS_PER_SESSION {
            return Err(errno::ENOSPC);
        }

        let sub_id = self.sessions[s_idx].next_sub_id;
        self.sessions[s_idx].next_sub_id = sub_id.wrapping_add(1).max(1);
        let mut pbuf = [0u8; MAX_DSD_TOPIC];
        pbuf[..pattern.len()].copy_from_slice(pattern);
        self.sessions[s_idx].subs.push(Subscription {
            id: sub_id,
            pattern: pbuf,
            pattern_len: pattern.len() as u8,
            overflow_policy,
        });

        let mut retained_pushed = 0u32;
        if (flags & DSD_SUB_RETAINED) != 0 {
            let sess = &mut self.sessions[s_idx];
            for entry in &self.retained {
                if topic_matches(pattern, entry.event.topic_bytes()) {
                    let mut ev = entry.event;
                    ev.hdr.op = DSD_OP_POLL_EVENT;
                    ev.hdr.status = 0;
                    if push_to_queue(&mut sess.queue, &mut sess.dropped_events, overflow_policy, ev)
                        .is_ok()
                    {
                        retained_pushed += 1;
                    }
                }
            }
        }

        let notify_needed = retained_pushed > 0 || !self.sessions[s_idx].queue.is_empty();
        Ok((sub_id, retained_pushed, notify_needed))
    }

    pub fn unsubscribe(&mut self, session_id: u64, pattern: &[u8]) -> Result<(), i64> {
        let s = self
            .sessions
            .iter_mut()
            .find(|s| s.session_id == session_id)
            .ok_or(errno::EBADF)?;
        let Some(pos) = s.subs.iter().position(|sub| sub.pattern_bytes() == pattern) else {
            return Err(errno::ENOENT);
        };
        let _ = s.subs.swap_remove(pos);
        Ok(())
    }

    /// نشر حدث من جلسة حية بعد التحقق من `ACL`، وإرجاع `(seq, notify_sessions)`.
    pub fn publish_from_session(
        &mut self,
        session_id: u64,
        graph: &GraphEngine,
        mut ev: DsdEventMsg,
        now_ns: u64,
    ) -> Result<(u64, Vec<u64>), i64> {
        let s = self
            .sessions
            .iter()
            .find(|s| s.session_id == session_id)
            .ok_or(errno::EBADF)?;
        let topic = ev.topic_bytes();
        if !is_valid_topic(topic, false) {
            return Err(errno::EINVAL);
        }
        let owned = graph.node_owned_by_session(session_id);
        if !can_publish(s.badge, owned, topic) {
            return Err(errno::EACCES);
        }
        ev.sender_badge = s.badge;
        ev.timestamp_ns = now_ns;
        Ok(self.dispatch_internal(ev))
    }

    /// نشر حدث نظامي موثوق داخلياً من `dsd` نفسه (`svc.<name>.ready` / `down`).
    pub fn publish_system_event(&mut self, mut ev: DsdEventMsg, now_ns: u64) -> (u64, Vec<u64>) {
        ev.timestamp_ns = now_ns;
        self.dispatch_internal(ev)
    }

    fn dispatch_internal(&mut self, mut ev: DsdEventMsg) -> (u64, Vec<u64>) {
        let seq = self.next_seq;
        self.next_seq = self.next_seq.wrapping_add(1).max(1);
        ev.seq = seq;
        ev.hdr.op = DSD_OP_POLL_EVENT;
        ev.hdr.status = 0;

        if (ev.flags & DSD_FLAG_RETAINED) != 0 {
            self.store_retained(ev);
        }

        let mut notify_sessions = Vec::new();
        let topic_copy = ev.topic;
        let topic_len = (ev.topic_len as usize).min(MAX_DSD_TOPIC);
        let topic = &topic_copy[..topic_len];

        for sess in self.sessions.iter_mut() {
            let mut matched_policy: Option<u8> = None;
            for sub in &sess.subs {
                if topic_matches(sub.pattern_bytes(), topic) {
                    matched_policy = Some(sub.overflow_policy);
                    break;
                }
            }
            if let Some(policy) = matched_policy {
                if push_to_queue(&mut sess.queue, &mut sess.dropped_events, policy, ev).is_ok() {
                    notify_sessions.push(sess.session_id);
                }
            }
        }
        (seq, notify_sessions)
    }

    fn store_retained(&mut self, ev: DsdEventMsg) {
        let hash = fnv1a_64(ev.topic_bytes());
        if let Some(slot) = self
            .retained
            .iter_mut()
            .find(|r| r.topic_hash == hash && r.event.topic_bytes() == ev.topic_bytes())
        {
            slot.event = ev;
            return;
        }
        if self.retained.len() >= MAX_RETAINED_TOPICS {
            let _ = self.retained.remove(0);
        }
        self.retained.push(RetainedEntry {
            topic_hash: hash,
            event: ev,
        });
    }

    pub fn poll_event(&mut self, session_id: u64) -> Result<Option<DsdEventMsg>, i64> {
        let sess = self
            .sessions
            .iter_mut()
            .find(|s| s.session_id == session_id)
            .ok_or(errno::EBADF)?;
        Ok(sess.queue.pop_front())
    }

    /// تسجيل حاجز انتظار لـ `DSD_OP_AWAIT`: يُرجع `Ok(Some(epoch_sum))` إن اكتملت كلها فوراً.
    pub fn register_await(
        &mut self,
        session_id: u64,
        reply_token: u64,
        req: &DsdAwaitMsg,
        graph: &GraphEngine,
    ) -> Result<Option<u32>, i64> {
        let n = req.count as usize;
        if n == 0 || n > MAX_AWAIT_TARGETS {
            return Err(errno::EINVAL);
        }
        let barrier = AwaitBarrier {
            session_id,
            reply_token,
            count: req.count,
            names: req.names,
        };
        if let Some(sum) = barrier.is_satisfied(graph) {
            return Ok(Some(sum));
        }
        if self.awaiters.len() >= MAX_AWAITERS {
            return Err(errno::ENOSPC);
        }
        self.awaiters.push(barrier);
        Ok(None)
    }

    /// فحص الحواجز المعلقة بعد أي تسجيل عقدة جديدة وإرجاع قائمة `(reply_token, epoch_sum)` الجاهزة للرد.
    pub fn resolve_ready_awaits(&mut self, graph: &GraphEngine) -> Vec<(u64, u32)> {
        let mut ready = Vec::new();
        let mut idx = 0usize;
        while idx < self.awaiters.len() {
            if let Some(epoch_sum) = self.awaiters[idx].is_satisfied(graph) {
                let aw = self.awaiters.swap_remove(idx);
                ready.push((aw.reply_token, epoch_sum));
            } else {
                idx += 1;
            }
        }
        ready
    }
}

fn push_to_queue(
    queue: &mut VecDeque<DsdEventMsg>,
    dropped: &mut u64,
    policy: u8,
    ev: DsdEventMsg,
) -> Result<(), i64> {
    if policy == DSD_OVERFLOW_KEEP_LATEST {
        if let Some(existing) = queue
            .iter_mut()
            .find(|old| old.topic_bytes() == ev.topic_bytes())
        {
            *existing = ev;
            return Ok(());
        }
    }
    if queue.len() >= MAX_SUB_QUEUE {
        match policy {
            DSD_OVERFLOW_DROP_OLDEST | DSD_OVERFLOW_KEEP_LATEST => {
                let _ = queue.pop_front();
                *dropped = dropped.saturating_add(1);
            }
            _ => {
                *dropped = dropped.saturating_add(1);
                return Err(errno::EAGAIN);
            }
        }
    }
    queue.push_back(ev);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::graph::RegisterNodeReq;
    use tamra_proto::{BADGE_ADMIN_PREFIX, BADGE_CLIENT_PREFIX};

    #[test]
    fn pubsub_retained_acl_and_deferred_await() {
        let mut graph = GraphEngine::new();
        let mut broker = BrokerEngine::new();

        let adm_sid = broker
            .open_session(BADGE_ADMIN_PREFIX | 1, 1, ServiceKind::Power)
            .unwrap();
        let cli_sid = broker
            .open_session(BADGE_CLIENT_PREFIX | 10, 10, ServiceKind::App)
            .unwrap();

        // Admin publishes retained power.state BEFORE client subscribes.
        let ev = DsdEventMsg::publish(b"power.state", b"awake", DSD_FLAG_RETAINED).unwrap();
        let (_seq, _) = broker.publish_from_session(adm_sid, &graph, ev, 100).unwrap();

        // Unprivileged client cannot publish on power.*.
        let bad = DsdEventMsg::publish(b"power.sleep", b"now", 0).unwrap();
        assert_eq!(
            broker.publish_from_session(cli_sid, &graph, bad, 101),
            Err(errno::EACCES)
        );

        // Client subscribes with DSD_SUB_RETAINED and receives cached power.state.
        let (_sub_id, ret_n, notify) = broker
            .subscribe(cli_sid, b"power.*", DSD_SUB_RETAINED, DSD_OVERFLOW_DROP_OLDEST)
            .unwrap();
        assert_eq!(ret_n, 1);
        assert!(notify);
        let got = broker.poll_event(cli_sid).unwrap().unwrap();
        assert_eq!(got.payload_bytes(), b"awake");

        // Deferred await barrier on ["display", "vfs"] stays parked until both register.
        let aw = DsdAwaitMsg::from_names(&[b"display", b"vfs"]).unwrap();
        assert_eq!(
            broker.register_await(cli_sid, 0xDEAD, &aw, &graph).unwrap(),
            None
        );
        graph
            .register_node(RegisterNodeReq {
                session_id: adm_sid,
                badge: BADGE_ADMIN_PREFIX | 1,
                pid: 2,
                kind: ServiceKind::Display,
                name: b"display",
                iface: b"tamra.display.v1",
                flags: 0,
            })
            .unwrap();
        assert!(broker.resolve_ready_awaits(&graph).is_empty());

        graph
            .register_node(RegisterNodeReq {
                session_id: adm_sid,
                badge: BADGE_ADMIN_PREFIX | 1,
                pid: 4,
                kind: ServiceKind::Vfs,
                name: b"vfs",
                iface: b"tamra.vfs.v1",
                flags: 0,
            })
            .unwrap();
        let resolved = broker.resolve_ready_awaits(&graph);
        assert_eq!(resolved, alloc::vec![(0xDEAD, 2)]);
    }
}
