// SPDX-License-Identifier: LicenseRef-Custom
// Copyright (c) 2026 Qtoom & Ameen. All rights reserved.

//! # dsd — خادم الموزّع الديناميكي للخدمات (`Dynamic Service Dispatch`)
//!
//! صفر صلاحيات عتادية (`Zero Hardware Caps`): يعمل فقط بـ `BOOT_FLAG_LOG_IO`.
//! يوفّر:
//! - الرسم البياني للخدمات والأجيال (`Epoch`) واكتشاف الواجهات + حواجز `DSD_OP_AWAIT`.
//! - حافلة المواضيع الثنائية (`Pub/Sub + Retained`) المحمية بشارات النواة (`Badge ACL`).
//! - وساطة أنفاق الذاكرة المشتركة المباشرة (`DirectLane` — `ShmRegion + Doorbells`).

#![no_std]
#![no_main]

extern crate alloc;

mod shm_pool;

use alloc::vec;
use alloc::vec::Vec;
use dsd_core::acl::is_protected_system_name;
use dsd_core::{BrokerEngine, GraphEngine, LaneMgr, LaneOpenReq, LaneSpec, RegisterNodeReq};
use libtamra::boot::{exit, monotonic_ns};
use libtamra::ipc::{Endpoint, cap_close};
use libtamra::rt::ServiceCtx;
use libtamra::waitset::Waitset;
use libtamra::{service_entry, tprintln};
use qet4_abi::errno;
use qet4_abi::syscall::{CAP_READ, CAP_WRITE, MAX_IPC_DATA_BYTES};
use shm_pool::LaneResources;
use tamra_ipc::codec::parse_header;
use tamra_ipc::{RecvMeta, RegistryClient, ServerEvent, ServiceServer};
use tamra_proto::dsd::{
    DSD_FLAG_RETAINED, DSD_FLAG_SYSTEM, DSD_LANE_FLAG_ASYNC, DSD_LANE_FLAG_BIDIR, DSD_OP_AWAIT,
    DSD_OP_FIND, DSD_OP_HELLO, DSD_OP_LANE_ACCEPT, DSD_OP_LANE_CLAIM, DSD_OP_LANE_CLOSE,
    DSD_OP_LANE_OPEN, DSD_OP_LANE_POLL, DSD_OP_PUBLISH, DSD_OP_POLL_EVENT, DSD_OP_REGISTER_NODE,
    DSD_OP_SUBSCRIBE, DSD_OP_UNSUBSCRIBE, DsdAwaitMsg, DsdEventMsg, DsdHelloMsg, DsdLaneMsg,
    DsdNodeMsg, DsdSubMsg,
};
use tamra_proto::{
    BOOT_FLAG_LOG_IO, MsgHeader, SYS_OP_SLEEP, SYS_OP_WAKE, ServiceKind, ServiceState,
    ServiceTelemetryMsg, TELEMETRY_FLAG_AWAKE, TELEMETRY_FLAG_SLEEPING, decode_pod,
    is_admin_badge,
};

const WS_KEY_SESS_BASE: u64 = 0x1_0000;
const AWAIT_SYNC_INTERVAL_NS: u64 = 10_000_000;

struct SessionRuntime {
    session_id: u64,
    ws_key: u64,
    badge: u64,
    pid: u64,
    sess_ro: Endpoint,
    push_wo: Endpoint,
}

struct DsdServerState {
    graph: GraphEngine,
    broker: BrokerEngine,
    lane_mgr: LaneMgr,
    sessions: Vec<SessionRuntime>,
    lane_res: Vec<LaneResources>,
    rx_buf: Vec<u8>,
    ops_count: u64,
    events_published: u64,
    sleeping: bool,
}

impl DsdServerState {
    fn new() -> Self {
        Self {
            graph: GraphEngine::new(),
            broker: BrokerEngine::new(),
            lane_mgr: LaneMgr::new(),
            sessions: Vec::new(),
            lane_res: Vec::new(),
            rx_buf: vec![0u8; MAX_IPC_DATA_BYTES],
            ops_count: 0,
            events_published: 0,
            sleeping: false,
        }
    }

    fn pulse_session(&self, session_id: u64) {
        if let Some(rt) = self.sessions.iter().find(|s| s.session_id == session_id) {
            let _ = rt.push_wo.send(&[], &[]);
        }
    }

    fn pulse_all(&self, targets: &[u64]) {
        for &sid in targets {
            self.pulse_session(sid);
        }
    }

    fn publish_service_event(&mut self, svc_name: &[u8], ready: bool, epoch: u32, now_ns: u64) {
        let mut topic = [0u8; tamra_proto::dsd::MAX_DSD_TOPIC];
        let suffix = if ready { b".ready".as_slice() } else { b".down".as_slice() };
        let prefix = b"svc.";
        let total = prefix.len() + svc_name.len() + suffix.len();
        if total > topic.len() {
            return;
        }
        topic[..prefix.len()].copy_from_slice(prefix);
        topic[prefix.len()..prefix.len() + svc_name.len()].copy_from_slice(svc_name);
        topic[prefix.len() + svc_name.len()..total].copy_from_slice(suffix);

        let payload = epoch.to_le_bytes();
        if let Some(mut ev) = DsdEventMsg::publish(
            &topic[..total],
            &payload,
            DSD_FLAG_RETAINED | DSD_FLAG_SYSTEM,
        ) {
            ev.epoch = epoch;
            let (_seq, notify) = self.broker.publish_system_event(ev, now_ns);
            self.events_published = self.events_published.saturating_add(1);
            self.pulse_all(&notify);
        }
    }

    fn publish_lane_notice(&mut self, session_id: u64, topic: &[u8], lane_id: u64, now_ns: u64) {
        let payload = lane_id.to_le_bytes();
        if let Some(ev) = DsdEventMsg::publish(topic, &payload, DSD_FLAG_SYSTEM) {
            let (_seq, notify) = self.broker.publish_system_event(ev, now_ns);
            self.pulse_all(&notify);
        }
        // إيقاظ الجلسة المستهدفة دائماً لتفقد عروض أو جاهزية الأنفاق حتى دون اشتراك بالاسم.
        self.pulse_session(session_id);
    }

    fn sync_from_init(&mut self, reg: &RegistryClient) {
        let Ok(cnt) = reg.managed_count() else {
            return;
        };
        let now = monotonic_ns();
        for i in 0..cnt {
            let Ok(st) = reg.managed_get(i) else {
                continue;
            };
            let kind = ServiceKind::from_u16(st.kind).unwrap_or(ServiceKind::App);
            let ready = st.state == ServiceState::Ready as u8 && st.published != 0;
            if let Some(changed) = self.graph.sync_external_node(st.name_bytes(), kind, st.pid, ready) {
                let name = st.name_bytes();
                self.publish_service_event(name, changed.alive, changed.epoch, now);
            }
        }
        self.resolve_awaiters();
    }

    fn resolve_awaiters(&mut self) {
        let resolved = self.broker.resolve_ready_awaits(&self.graph);
        for (token, epoch_sum) in resolved {
            let mut rep = DsdAwaitMsg::empty(0);
            rep.epoch_sum = epoch_sum;
            let _ = ServiceServer::reply_pod(token, &rep, &[]);
        }
    }

    fn handle_hello(&mut self, ws: &Waitset, payload: &[u8], meta: &RecvMeta) {
        close_unused_caps(meta, 0);
        let Some(req) = decode_pod::<DsdHelloMsg>(payload) else {
            let _ = ServiceServer::reply_status(meta.reply_token, DSD_OP_HELLO, errno::EINVAL);
            return;
        };
        let kind = ServiceKind::from_u16(req.kind).unwrap_or(ServiceKind::App);

        let Ok(sess_ep) = Endpoint::create() else {
            let _ = ServiceServer::reply_status(meta.reply_token, DSD_OP_HELLO, errno::ENOMEM);
            return;
        };
        let Ok(push_ep) = Endpoint::create() else {
            let _ = ServiceServer::reply_status(meta.reply_token, DSD_OP_HELLO, errno::ENOMEM);
            return;
        };

        let Ok(session_id) = self.broker.open_session(meta.badge, meta.sender_pid, kind) else {
            let _ = ServiceServer::reply_status(meta.reply_token, DSD_OP_HELLO, errno::ENOSPC);
            return;
        };

        let Ok(sess_wo) = sess_ep.mint_self(CAP_WRITE, session_id) else {
            let _ = self.broker.close_session(session_id, &mut self.graph);
            let _ = ServiceServer::reply_status(meta.reply_token, DSD_OP_HELLO, errno::ENOSPC);
            return;
        };
        let Ok(sess_ro) = sess_ep.mint_self(CAP_READ, 0) else {
            let _ = self.broker.close_session(session_id, &mut self.graph);
            let _ = ServiceServer::reply_status(meta.reply_token, DSD_OP_HELLO, errno::ENOSPC);
            return;
        };
        drop(sess_ep);

        let Ok(push_ro) = push_ep.mint_self(CAP_READ, 0) else {
            let _ = self.broker.close_session(session_id, &mut self.graph);
            let _ = ServiceServer::reply_status(meta.reply_token, DSD_OP_HELLO, errno::ENOSPC);
            return;
        };
        let Ok(push_wo) = push_ep.mint_self(CAP_WRITE, 0) else {
            let _ = self.broker.close_session(session_id, &mut self.graph);
            let _ = ServiceServer::reply_status(meta.reply_token, DSD_OP_HELLO, errno::ENOSPC);
            return;
        };
        drop(push_ep);

        let ws_key = WS_KEY_SESS_BASE + session_id;
        if ws.add_endpoint(sess_ro.cap_slot(), ws_key).is_err() {
            let _ = self.broker.close_session(session_id, &mut self.graph);
            let _ = ServiceServer::reply_status(meta.reply_token, DSD_OP_HELLO, errno::ENOSPC);
            return;
        }

        let mut rep = DsdHelloMsg::empty(0);
        rep.kind = kind as u16;
        rep.session_id = session_id;

        if ServiceServer::reply_pod(
            meta.reply_token,
            &rep,
            &[sess_wo.into_raw(), push_ro.into_raw()],
        )
        .is_err()
        {
            let _ = ws.del_endpoint(sess_ro.cap_slot());
            let _ = self.broker.close_session(session_id, &mut self.graph);
            return;
        }

        self.sessions.push(SessionRuntime {
            session_id,
            ws_key,
            badge: meta.badge,
            pid: meta.sender_pid,
            sess_ro,
            push_wo,
        });
        self.ops_count = self.ops_count.saturating_add(1);
    }

    fn handle_session_readable(&mut self, reg: &RegistryClient, key: u64) {
        let Some(rt_idx) = self.sessions.iter().position(|s| s.ws_key == key) else {
            return;
        };
        let session_id = self.sessions[rt_idx].session_id;
        let owner_badge = self.sessions[rt_idx].badge;
        let owner_pid = self.sessions[rt_idx].pid;

        loop {
            let meta = {
                let Some(rt) = self.sessions.get(rt_idx) else {
                    break;
                };
                match rt.sess_ro.try_recv(&mut self.rx_buf) {
                    Ok(m) => m,
                    Err(code) if code == errno::ETIMEDOUT || code == errno::EAGAIN => break,
                    Err(_) => break,
                }
            };
            close_unused_caps(&meta, 0);
            let payload_len = meta.data_len;
            let req_bytes = self.rx_buf[..payload_len].to_vec();
            let Ok(hdr) = parse_header(&req_bytes) else {
                if meta.reply_token != 0 {
                    let _ = ServiceServer::reply_status(meta.reply_token, 0, errno::EINVAL);
                }
                continue;
            };

            self.ops_count = self.ops_count.saturating_add(1);
            match hdr.op {
                DSD_OP_REGISTER_NODE => {
                    self.handle_register_node(reg, session_id, owner_badge, owner_pid, &req_bytes, &meta);
                }
                DSD_OP_FIND => self.handle_find(reg, &req_bytes, &meta),
                DSD_OP_AWAIT => self.handle_await(reg, session_id, &req_bytes, &meta),
                DSD_OP_SUBSCRIBE => self.handle_subscribe(session_id, &req_bytes, &meta),
                DSD_OP_UNSUBSCRIBE => self.handle_unsubscribe(session_id, &req_bytes, &meta),
                DSD_OP_PUBLISH => self.handle_publish(session_id, &req_bytes, &meta),
                DSD_OP_POLL_EVENT => self.handle_poll_event(session_id, &meta),
                DSD_OP_LANE_OPEN => {
                    self.handle_lane_open(session_id, owner_badge, &req_bytes, &meta);
                }
                DSD_OP_LANE_POLL => self.handle_lane_poll(session_id, &meta),
                DSD_OP_LANE_ACCEPT => self.handle_lane_accept(session_id, &req_bytes, &meta),
                DSD_OP_LANE_CLAIM => self.handle_lane_claim(session_id, &req_bytes, &meta),
                DSD_OP_LANE_CLOSE => self.handle_lane_close(session_id, &req_bytes, &meta),
                other => {
                    let _ = ServiceServer::reply_status(meta.reply_token, other, errno::ENOSYS);
                }
            }
        }
    }

    fn verify_node_registration(
        &self,
        reg: &RegistryClient,
        badge: u64,
        sender_pid: u64,
        name: &[u8],
    ) -> bool {
        if is_admin_badge(badge) {
            return true;
        }
        if let Ok(st) = reg.query_status(name) {
            return st.pid != 0 && st.pid == sender_pid;
        }
        !is_protected_system_name(name)
    }

    fn handle_register_node(
        &mut self,
        reg: &RegistryClient,
        session_id: u64,
        badge: u64,
        pid: u64,
        payload: &[u8],
        meta: &RecvMeta,
    ) {
        let Some(req) = decode_pod::<DsdNodeMsg>(payload) else {
            let _ = ServiceServer::reply_status(meta.reply_token, DSD_OP_REGISTER_NODE, errno::EINVAL);
            return;
        };
        let name = req.name_bytes();
        let iface = req.iface_bytes();
        let Some(kind) = ServiceKind::from_u16(req.kind) else {
            let _ = ServiceServer::reply_status(meta.reply_token, DSD_OP_REGISTER_NODE, errno::EINVAL);
            return;
        };
        if !self.verify_node_registration(reg, badge, pid, name) {
            let _ = ServiceServer::reply_status(meta.reply_token, DSD_OP_REGISTER_NODE, errno::EACCES);
            return;
        }

        match self.graph.register_node(RegisterNodeReq {
            session_id,
            badge,
            pid,
            kind,
            name,
            iface,
            flags: req.flags,
        }) {
            Ok(info) => {
                let mut rep = req;
                rep.hdr = MsgHeader::new(DSD_OP_REGISTER_NODE, 0);
                rep.epoch = info.epoch;
                rep.pid = info.pid;
                let _ = ServiceServer::reply_pod(meta.reply_token, &rep, &[]);
                let now = monotonic_ns();
                self.publish_service_event(name, true, info.epoch, now);
                self.resolve_awaiters();
            }
            Err(code) => {
                let _ = ServiceServer::reply_status(meta.reply_token, DSD_OP_REGISTER_NODE, code);
            }
        }
    }

    fn handle_find(&mut self, reg: &RegistryClient, payload: &[u8], meta: &RecvMeta) {
        let Some(req) = decode_pod::<DsdNodeMsg>(payload) else {
            let _ = ServiceServer::reply_status(meta.reply_token, DSD_OP_FIND, errno::EINVAL);
            return;
        };
        if self
            .graph
            .find_alive(req.name_bytes(), req.iface_bytes())
            .is_none()
        {
            self.sync_from_init(reg);
        }
        let Some(node) = self.graph.find_alive(req.name_bytes(), req.iface_bytes()) else {
            let _ = ServiceServer::reply_status(meta.reply_token, DSD_OP_FIND, errno::ENOENT);
            return;
        };
        let mut rep = DsdNodeMsg::empty(DSD_OP_FIND, 0);
        rep.kind = node.kind as u16;
        rep.name_len = node.name_len;
        rep.iface_len = node.iface_len;
        rep.epoch = node.epoch;
        rep.pid = node.pid;
        rep.flags = node.flags;
        rep.name = node.name;
        rep.iface = node.iface;
        let _ = ServiceServer::reply_pod(meta.reply_token, &rep, &[]);
    }

    fn handle_await(
        &mut self,
        reg: &RegistryClient,
        session_id: u64,
        payload: &[u8],
        meta: &RecvMeta,
    ) {
        let Some(req) = decode_pod::<DsdAwaitMsg>(payload) else {
            let _ = ServiceServer::reply_status(meta.reply_token, DSD_OP_AWAIT, errno::EINVAL);
            return;
        };
        self.sync_from_init(reg);
        match self
            .broker
            .register_await(session_id, meta.reply_token, &req, &self.graph)
        {
            Ok(Some(epoch_sum)) => {
                let mut rep = DsdAwaitMsg::empty(0);
                rep.count = req.count;
                rep.epoch_sum = epoch_sum;
                let _ = ServiceServer::reply_pod(meta.reply_token, &rep, &[]);
            }
            Ok(None) => {
                // `reply_token` مُعلَّق في `BrokerEngine` حتى تصبح جميع العقد جاهزة.
            }
            Err(code) => {
                let _ = ServiceServer::reply_status(meta.reply_token, DSD_OP_AWAIT, code);
            }
        }
    }

    fn handle_subscribe(&mut self, session_id: u64, payload: &[u8], meta: &RecvMeta) {
        let Some(mut req) = decode_pod::<DsdSubMsg>(payload) else {
            let _ = ServiceServer::reply_status(meta.reply_token, DSD_OP_SUBSCRIBE, errno::EINVAL);
            return;
        };
        let pattern = req.topic_bytes();
        match self
            .broker
            .subscribe(session_id, pattern, req.flags, req.overflow_policy)
        {
            Ok((sub_id, retained_queued, notify_needed)) => {
                req.hdr = MsgHeader::new(DSD_OP_SUBSCRIBE, 0);
                req.sub_id = sub_id;
                req.retained_queued = retained_queued;
                let _ = ServiceServer::reply_pod(meta.reply_token, &req, &[]);
                if notify_needed {
                    self.pulse_session(session_id);
                }
            }
            Err(code) => {
                let _ = ServiceServer::reply_status(meta.reply_token, DSD_OP_SUBSCRIBE, code);
            }
        }
    }

    fn handle_unsubscribe(&mut self, session_id: u64, payload: &[u8], meta: &RecvMeta) {
        let Some(req) = decode_pod::<DsdSubMsg>(payload) else {
            let _ = ServiceServer::reply_status(meta.reply_token, DSD_OP_UNSUBSCRIBE, errno::EINVAL);
            return;
        };
        let status = match self.broker.unsubscribe(session_id, req.topic_bytes()) {
            Ok(()) => 0,
            Err(code) => code,
        };
        let _ = ServiceServer::reply_status(meta.reply_token, DSD_OP_UNSUBSCRIBE, status);
    }

    fn handle_publish(&mut self, session_id: u64, payload: &[u8], meta: &RecvMeta) {
        let Some(req) = decode_pod::<DsdEventMsg>(payload) else {
            let _ = ServiceServer::reply_status(meta.reply_token, DSD_OP_PUBLISH, errno::EINVAL);
            return;
        };
        let now = monotonic_ns();
        match self
            .broker
            .publish_from_session(session_id, &self.graph, req, now)
        {
            Ok((seq, notify_list)) => {
                self.events_published = self.events_published.saturating_add(1);
                let mut rep = MsgHeader::new(DSD_OP_PUBLISH, 0);
                rep.status = seq as i64;
                let _ = ServiceServer::reply_pod(meta.reply_token, &rep, &[]);
                self.pulse_all(&notify_list);
            }
            Err(code) => {
                let _ = ServiceServer::reply_status(meta.reply_token, DSD_OP_PUBLISH, code);
            }
        }
    }

    fn handle_poll_event(&mut self, session_id: u64, meta: &RecvMeta) {
        match self.broker.poll_event(session_id) {
            Ok(Some(mut ev)) => {
                ev.hdr = MsgHeader::new(DSD_OP_POLL_EVENT, 0);
                let _ = ServiceServer::reply_pod(meta.reply_token, &ev, &[]);
            }
            Ok(None) => {
                let _ = ServiceServer::reply_status(meta.reply_token, DSD_OP_POLL_EVENT, errno::EAGAIN);
            }
            Err(code) => {
                let _ = ServiceServer::reply_status(meta.reply_token, DSD_OP_POLL_EVENT, code);
            }
        }
    }

    fn handle_lane_open(&mut self, session_id: u64, client_badge: u64, payload: &[u8], meta: &RecvMeta) {
        let Some(req) = decode_pod::<DsdLaneMsg>(payload) else {
            let _ = ServiceServer::reply_status(meta.reply_token, DSD_OP_LANE_OPEN, errno::EINVAL);
            return;
        };
        let Some(target) = self.graph.find_alive(req.target_bytes(), req.iface_bytes()).copied() else {
            let _ = ServiceServer::reply_status(meta.reply_token, DSD_OP_LANE_OPEN, errno::ENOENT);
            return;
        };
        if target.owner_session == 0 {
            let _ = ServiceServer::reply_status(meta.reply_token, DSD_OP_LANE_OPEN, errno::ECONNREFUSED);
            return;
        }
        let bidir = (req.flags & DSD_LANE_FLAG_BIDIR) != 0;
        let async_mode = (req.flags & DSD_LANE_FLAG_ASYNC) != 0;
        let open_reply = if async_mode { 0 } else { meta.reply_token };

        let offer = match self.lane_mgr.create_offer(LaneOpenReq {
            client_session: session_id,
            server_session: target.owner_session,
            client_badge,
            server_badge: target.owner_badge,
            pages_per_dir: req.pages_per_dir,
            bidir,
            async_mode,
            open_reply_token: open_reply,
        }) {
            Ok(o) => o,
            Err(code) => {
                let _ = ServiceServer::reply_status(meta.reply_token, DSD_OP_LANE_OPEN, code);
                return;
            }
        };

        let Ok(res) = LaneResources::allocate(offer.lane_id, req.pages_per_dir as usize, bidir) else {
            let _ = self.lane_mgr.close_lane(session_id, offer.lane_id);
            let _ = ServiceServer::reply_status(meta.reply_token, DSD_OP_LANE_OPEN, errno::ENOMEM);
            return;
        };
        self.lane_res.push(res);

        if async_mode {
            let mut rep = DsdLaneMsg::empty(DSD_OP_LANE_OPEN, 0);
            rep.lane_id = offer.lane_id;
            rep.pages_per_dir = offer.pages_per_dir;
            rep.flags = req.flags;
            rep.shm_pages = offer.total_pages() as u16;
            let _ = ServiceServer::reply_pod(meta.reply_token, &rep, &[]);
        }

        let now = monotonic_ns();
        self.publish_lane_notice(target.owner_session, b"dsd.lane.offer", offer.lane_id, now);
    }

    fn take_or_find_lane_res_mut(&mut self, lane_id: u64) -> Option<&mut LaneResources> {
        self.lane_res.iter_mut().find(|r| r.lane_id == lane_id)
    }

    fn remove_lane_res(&mut self, lane_id: u64) {
        if let Some(pos) = self.lane_res.iter().position(|r| r.lane_id == lane_id) {
            let res = self.lane_res.swap_remove(pos);
            res.mark_rings_closed();
            drop(res);
        }
    }

    fn handle_lane_poll(&mut self, session_id: u64, meta: &RecvMeta) {
        let Some(offer) = self.lane_mgr.poll_next_offer(session_id) else {
            let _ = ServiceServer::reply_status(meta.reply_token, DSD_OP_LANE_POLL, errno::EAGAIN);
            return;
        };
        let Some(caps) = self
            .take_or_find_lane_res_mut(offer.lane_id)
            .and_then(|r| r.mint_for_server().ok())
        else {
            let _ = ServiceServer::reply_status(meta.reply_token, DSD_OP_LANE_POLL, errno::ENOSPC);
            return;
        };

        let mut rep = DsdLaneMsg::empty(DSD_OP_LANE_POLL, 0);
        rep.lane_id = offer.lane_id;
        rep.pages_per_dir = offer.pages_per_dir;
        rep.flags = if offer.bidir { DSD_LANE_FLAG_BIDIR } else { 0 };
        rep.shm_pages = offer.total_pages() as u16;
        rep.tx_page_off = if offer.bidir { offer.pages_per_dir as u16 } else { u16::MAX };
        rep.rx_page_off = 0;
        rep.peer_badge = offer.client_badge;

        if ServiceServer::reply_pod(meta.reply_token, &rep, &caps).is_err() {
            for c in caps {
                let _ = cap_close(c);
            }
        }
    }

    fn deliver_lane_to_client(&mut self, spec: LaneSpec, reply_token: u64, op: u16) -> Result<(), i64> {
        let caps = self
            .take_or_find_lane_res_mut(spec.lane_id)
            .ok_or(errno::ENOENT)?
            .mint_for_client_and_release_bells()?;

        let mut rep = DsdLaneMsg::empty(op, 0);
        rep.lane_id = spec.lane_id;
        rep.pages_per_dir = spec.pages_per_dir;
        rep.accepted = 1;
        rep.flags = if spec.bidir { DSD_LANE_FLAG_BIDIR } else { 0 };
        rep.shm_pages = spec.total_pages() as u16;
        rep.tx_page_off = 0;
        rep.rx_page_off = if spec.bidir { spec.pages_per_dir as u16 } else { u16::MAX };
        rep.peer_badge = spec.server_badge;

        if ServiceServer::reply_pod(reply_token, &rep, &caps).is_err() {
            for c in caps {
                let _ = cap_close(c);
            }
            return Err(errno::EPIPE);
        }
        Ok(())
    }

    fn handle_lane_accept(&mut self, session_id: u64, payload: &[u8], meta: &RecvMeta) {
        let Some(req) = decode_pod::<DsdLaneMsg>(payload) else {
            let _ = ServiceServer::reply_status(meta.reply_token, DSD_OP_LANE_ACCEPT, errno::EINVAL);
            return;
        };
        let accepted = req.accepted != 0;
        let spec = match self.lane_mgr.accept_offer(session_id, req.lane_id, accepted) {
            Ok(s) => s,
            Err(code) => {
                let _ = ServiceServer::reply_status(meta.reply_token, DSD_OP_LANE_ACCEPT, code);
                return;
            }
        };

        if !accepted {
            if !spec.async_mode && spec.open_reply_token != 0 {
                let _ = ServiceServer::reply_status(
                    spec.open_reply_token,
                    DSD_OP_LANE_OPEN,
                    errno::EACCES,
                );
            }
            self.remove_lane_res(spec.lane_id);
            let _ = ServiceServer::reply_status(meta.reply_token, DSD_OP_LANE_ACCEPT, 0);
            return;
        }

        if spec.async_mode {
            let _ = ServiceServer::reply_status(meta.reply_token, DSD_OP_LANE_ACCEPT, 0);
            let now = monotonic_ns();
            self.publish_lane_notice(spec.client_session, b"dsd.lane.ready", spec.lane_id, now);
        } else {
            let res = self.deliver_lane_to_client(spec, spec.open_reply_token, DSD_OP_LANE_OPEN);
            if let Err(code) = res {
                let _ = ServiceServer::reply_status(spec.open_reply_token, DSD_OP_LANE_OPEN, code);
                let _ = self.lane_mgr.close_lane(session_id, spec.lane_id);
                self.remove_lane_res(spec.lane_id);
                let _ = ServiceServer::reply_status(meta.reply_token, DSD_OP_LANE_ACCEPT, code);
                return;
            }
            let _ = ServiceServer::reply_status(meta.reply_token, DSD_OP_LANE_ACCEPT, 0);
        }
    }

    fn handle_lane_claim(&mut self, session_id: u64, payload: &[u8], meta: &RecvMeta) {
        let Some(req) = decode_pod::<DsdLaneMsg>(payload) else {
            let _ = ServiceServer::reply_status(meta.reply_token, DSD_OP_LANE_CLAIM, errno::EINVAL);
            return;
        };
        let spec = match self.lane_mgr.claim_async(session_id, req.lane_id) {
            Ok(s) => s,
            Err(code) => {
                let _ = ServiceServer::reply_status(meta.reply_token, DSD_OP_LANE_CLAIM, code);
                return;
            }
        };
        if let Err(code) = self.deliver_lane_to_client(spec, meta.reply_token, DSD_OP_LANE_CLAIM) {
            let _ = ServiceServer::reply_status(meta.reply_token, DSD_OP_LANE_CLAIM, code);
            let _ = self.lane_mgr.close_lane(session_id, spec.lane_id);
            self.remove_lane_res(spec.lane_id);
        }
    }

    fn handle_lane_close(&mut self, session_id: u64, payload: &[u8], meta: &RecvMeta) {
        let Some(req) = decode_pod::<DsdLaneMsg>(payload) else {
            let _ = ServiceServer::reply_status(meta.reply_token, DSD_OP_LANE_CLOSE, errno::EINVAL);
            return;
        };
        match self.lane_mgr.close_lane(session_id, req.lane_id) {
            Ok(spec) => {
                self.remove_lane_res(spec.lane_id);
                let peer = if spec.client_session == session_id {
                    spec.server_session
                } else {
                    spec.client_session
                };
                self.pulse_session(peer);
                let _ = ServiceServer::reply_status(meta.reply_token, DSD_OP_LANE_CLOSE, 0);
            }
            Err(code) => {
                let _ = ServiceServer::reply_status(meta.reply_token, DSD_OP_LANE_CLOSE, code);
            }
        }
    }

    fn handle_peer_closed(&mut self, ws: &Waitset, key: u64) {
        let Some(pos) = self.sessions.iter().position(|s| s.ws_key == key) else {
            return;
        };
        let rt = self.sessions.swap_remove(pos);
        let _ = ws.del_endpoint(rt.sess_ro.cap_slot());
        let sid = rt.session_id;
        drop(rt);

        let now = monotonic_ns();
        let closed_lanes = self.lane_mgr.cleanup_session(sid);
        let closed_lane_count = closed_lanes.len();
        for spec in closed_lanes {
            if !spec.async_mode && !spec.client_claimed && spec.open_reply_token != 0 {
                let _ = ServiceServer::reply_status(
                    spec.open_reply_token,
                    DSD_OP_LANE_OPEN,
                    errno::EPIPE,
                );
            }
            self.remove_lane_res(spec.lane_id);
            let other = if spec.client_session == sid {
                spec.server_session
            } else {
                spec.client_session
            };
            self.pulse_session(other);
        }

        if let Some(outcome) = self.broker.close_session(sid, &mut self.graph) {
            for token in outcome.dropped_await_tokens {
                let _ = ServiceServer::reply_status(token, DSD_OP_AWAIT, errno::EPIPE);
            }
            for node in outcome.downed_nodes {
                self.publish_service_event(node.name_bytes(), false, node.epoch, now);
            }
        }
        tprintln!(
            "[dsd] session {} closed -> cleaned lanes={} active_sessions={} active_nodes={}",
            sid,
            closed_lane_count,
            self.broker.session_count(),
            self.graph.active_count()
        );
    }

    fn handle_inspect(&self, meta: &RecvMeta) {
        let mut tel = ServiceTelemetryMsg::empty(ServiceKind::Dispatch as u16, 0);
        tel.power_flags = if self.sleeping {
            TELEMETRY_FLAG_SLEEPING
        } else {
            TELEMETRY_FLAG_AWAKE
        };
        tel.active_objects = (self.broker.session_count() + self.lane_mgr.active_count()) as u32;
        tel.metric_aux = self.graph.active_count() as u32;
        tel.ops_count = self.ops_count;
        tel.secondary_count = self.events_published;
        let _ = ServiceServer::reply_pod(meta.reply_token, &tel, &[]);
    }

    fn handle_sleep_wake(&mut self, sleep: bool, meta: &RecvMeta) {
        self.sleeping = sleep;
        let op = if sleep { SYS_OP_SLEEP } else { SYS_OP_WAKE };
        let _ = ServiceServer::reply_status(meta.reply_token, op, 0);
    }
}

fn close_unused_caps(meta: &RecvMeta, keep_count: usize) {
    for i in keep_count..meta.cap_count {
        if let Some(slot) = meta.cap(i) {
            let _ = cap_close(slot);
        }
    }
}

fn dsd_main(ctx: &ServiceCtx) -> ! {
    tprintln!("[dsd] starting pid={} flags=0x{:x}", ctx.self_pid, ctx.flags);
    if (ctx.flags & BOOT_FLAG_LOG_IO) == 0 {
        exit(1);
    }

    let reg = RegistryClient::from_ctx(ctx).unwrap_or_else(|e| {
        tprintln!("[dsd] ERR: invalid registry ctx ({})", e);
        exit(2);
    });

    let mut server = ServiceServer::publish(&reg, b"dsd", ServiceKind::Dispatch).unwrap_or_else(|e| {
        tprintln!("[dsd] ERR: publish 'dsd' failed ({})", e);
        exit(3);
    });

    let mut state = DsdServerState::new();
    state.sync_from_init(&reg);

    tprintln!(
        "[dsd] service 'dsd' Ready (nodes={}, retained={}, max_lanes=32)",
        state.graph.active_count(),
        state.broker.retained_count()
    );

    loop {
        let timeout = if state.broker.has_awaiters() {
            AWAIT_SYNC_INTERVAL_NS
        } else {
            u64::MAX
        };
        let ws = *server.waitset();
        let keep = match server.dispatch_once(timeout, |ev| match ev {
            ServerEvent::Request {
                op,
                payload,
                meta,
                ..
            } => {
                if op == DSD_OP_HELLO {
                    state.handle_hello(&ws, payload, &meta);
                } else {
                    close_unused_caps(&meta, 0);
                    let _ = ServiceServer::reply_status(meta.reply_token, op, errno::EINVAL);
                }
            }
            ServerEvent::EndpointReadable { key, .. } => {
                state.handle_session_readable(&reg, key);
            }
            ServerEvent::PeerClosed { key, .. } => {
                state.handle_peer_closed(&ws, key);
            }
            ServerEvent::Timeout => {
                if state.broker.has_awaiters() {
                    state.sync_from_init(&reg);
                }
            }
            ServerEvent::Inspect { meta } => state.handle_inspect(&meta),
            ServerEvent::Sleep { meta } => state.handle_sleep_wake(true, &meta),
            ServerEvent::Wake { meta } => state.handle_sleep_wake(false, &meta),
            ServerEvent::Shutdown => {}
            _ => {}
        }) {
            Ok(v) => v,
            Err(e) => {
                tprintln!("[dsd] dispatch error ({})", e);
                break;
            }
        };
        if !keep {
            break;
        }
    }

    tprintln!("[dsd] shutting down cleanly");
    exit(0);
}

service_entry!(dsd_main);
