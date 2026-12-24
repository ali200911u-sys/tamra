// SPDX-License-Identifier: LicenseRef-Custom
// Copyright (c) 2026 Qtoom & Ameen. All rights reserved.

//! عميل الموزّع الديناميكي للخدمات [`DsdClient`] للتخاطب مع خادم `dsd`.

use alloc::vec;
use libtamra::ipc::{Endpoint, RecvMeta, cap_close};
use qet4_abi::errno;
use qet4_abi::syscall::MAX_IPC_DATA_BYTES;
use tamra_proto::dsd::{
    DSD_LANE_FLAG_ASYNC, DSD_OP_FIND, DSD_OP_LANE_ACCEPT, DSD_OP_LANE_CLAIM,
    DSD_OP_LANE_CLOSE, DSD_OP_LANE_POLL, DSD_OP_POLL_EVENT, DSD_OP_REGISTER_NODE,
    DSD_OP_SUBSCRIBE, DSD_OP_UNSUBSCRIBE, DsdAwaitMsg, DsdEventMsg, DsdHelloMsg, DsdLaneMsg,
    DsdNodeMsg, DsdSubMsg,
};
use tamra_proto::{MsgHeader, ServiceKind, decode_pod};

use crate::client::{RegistryClient, ServiceClient};
use crate::codec::{IpcResult, pack_pod, parse_header, unpack_reply};
use crate::lane::DirectLane;

/// عميل جلسة معزول للتعامل مع خادم `dsd` (`Pub/Sub + Graph + DirectLane`).
pub struct DsdClient {
    sess_ep: ServiceClient,
    push_ep: Endpoint,
    session_id: u64,
}

impl DsdClient {
    /// الاتصال بخادم `dsd` وفتح جلسة معزولة بـ `Endpoint` خاص ومقبض إيقاظ `push_ep`.
    pub fn connect(reg: &RegistryClient, kind: ServiceKind) -> IpcResult<Self> {
        Self::connect_with_timeout(reg, kind, 3000)
    }

    pub fn connect_with_timeout(
        reg: &RegistryClient,
        kind: ServiceKind,
        timeout_ms: u64,
    ) -> IpcResult<Self> {
        let boot_ep = reg.wait_connect(b"dsd", timeout_ms)?;
        let req = DsdHelloMsg::new(kind as u16, 0);
        let (rep, meta) = boot_ep.call_pod::<DsdHelloMsg, DsdHelloMsg>(&req, &[])?;
        let Some(sess_cap) = meta.cap(0) else {
            return Err(errno::EBADF);
        };
        let Some(push_cap) = meta.cap(1) else {
            let _ = cap_close(sess_cap);
            return Err(errno::EBADF);
        };
        Ok(Self {
            sess_ep: ServiceClient::new(
                Endpoint::from_raw(sess_cap),
                boot_ep.peer_pid(),
                rep.session_id,
            ),
            push_ep: Endpoint::from_raw(push_cap),
            session_id: rep.session_id,
        })
    }

    pub const fn session_id(&self) -> u64 {
        self.session_id
    }

    pub const fn push_cap(&self) -> u64 {
        self.push_ep.cap_slot()
    }

    pub fn drain_push_bell(&self) {
        let mut dummy = [0u8; 8];
        while self.push_ep.try_recv(&mut dummy).is_ok() {}
    }

    pub fn register_node(
        &self,
        kind: ServiceKind,
        name: &[u8],
        iface: &[u8],
        flags: u64,
    ) -> IpcResult<DsdNodeMsg> {
        let req = DsdNodeMsg::new(DSD_OP_REGISTER_NODE, kind as u16, name, iface, flags)
            .ok_or(errno::EINVAL)?;
        let (rep, _) = self.sess_ep.call_pod::<DsdNodeMsg, DsdNodeMsg>(&req, &[])?;
        Ok(rep)
    }

    pub fn find(&self, name: &[u8], iface: &[u8]) -> IpcResult<DsdNodeMsg> {
        let req = DsdNodeMsg::new(DSD_OP_FIND, 0, name, iface, 0).ok_or(errno::EINVAL)?;
        let (rep, _) = self.sess_ep.call_pod::<DsdNodeMsg, DsdNodeMsg>(&req, &[])?;
        Ok(rep)
    }

    pub fn await_ready(&self, targets: &[&[u8]]) -> IpcResult<u32> {
        let req = DsdAwaitMsg::from_names(targets).ok_or(errno::EINVAL)?;
        let (rep, _) = self.sess_ep.call_pod::<DsdAwaitMsg, DsdAwaitMsg>(&req, &[])?;
        Ok(rep.epoch_sum)
    }

    pub fn subscribe(
        &self,
        pattern: &[u8],
        flags: u32,
        overflow_policy: u8,
    ) -> IpcResult<DsdSubMsg> {
        let req = DsdSubMsg::new(DSD_OP_SUBSCRIBE, pattern, flags, overflow_policy)
            .ok_or(errno::EINVAL)?;
        let (rep, _) = self.sess_ep.call_pod::<DsdSubMsg, DsdSubMsg>(&req, &[])?;
        Ok(rep)
    }

    pub fn unsubscribe(&self, pattern: &[u8]) -> IpcResult<()> {
        let req = DsdSubMsg::new(DSD_OP_UNSUBSCRIBE, pattern, 0, 0).ok_or(errno::EINVAL)?;
        let _ = self.sess_ep.call_pod::<DsdSubMsg, MsgHeader>(&req, &[])?;
        Ok(())
    }

    pub fn publish(&self, topic: &[u8], payload: &[u8], flags: u32) -> IpcResult<u64> {
        let req = DsdEventMsg::publish(topic, payload, flags).ok_or(errno::EINVAL)?;
        let mut tx = [0u8; 512];
        let n = pack_pod(&req, &mut tx)?;
        let mut rx = vec![0u8; 128];
        let meta = self.sess_ep.call_bytes(&tx[..n], &[], &mut rx)?;
        let hdr = parse_header(&rx[..meta.data_len])?;
        if hdr.status < 0 {
            return Err(hdr.status);
        }
        Ok(hdr.status as u64)
    }

    pub fn poll_event(&self) -> IpcResult<Option<DsdEventMsg>> {
        let req = MsgHeader::new(DSD_OP_POLL_EVENT, 0);
        let mut rx = vec![0u8; MAX_IPC_DATA_BYTES];
        let meta = self.sess_ep.call_raw(&req, &[], &mut rx)?;
        let hdr = parse_header(&rx[..meta.data_len])?;
        if hdr.status == errno::EAGAIN {
            return Ok(None);
        }
        if hdr.status < 0 {
            return Err(hdr.status);
        }
        let ev: DsdEventMsg = decode_pod(&rx[..meta.data_len]).ok_or(errno::EINVAL)?;
        Ok(Some(ev))
    }

    pub fn wait_event(&self, timeout_ns: u64) -> IpcResult<DsdEventMsg> {
        loop {
            if let Some(ev) = self.poll_event()? {
                return Ok(ev);
            }
            self.push_ep.recv(&mut [], timeout_ns)?;
            self.drain_push_bell();
        }
    }

    /// فتح نفق مباشر تزامنياً (ينتظر حتى يقبل الخادم المستهدف عبر `DSD_OP_LANE_ACCEPT`).
    pub fn open_lane(
        &self,
        target: &[u8],
        iface: &[u8],
        pages_per_dir: u8,
        bidir: bool,
    ) -> IpcResult<DirectLane> {
        let req = DsdLaneMsg::open_request(target, iface, pages_per_dir, bidir)
            .ok_or(errno::EINVAL)?;
        let (rep, meta) = self.sess_ep.call_pod::<DsdLaneMsg, DsdLaneMsg>(&req, &[])?;
        DirectLane::from_handoff(&rep, &meta)
    }

    /// طلب نفق مباشر دون حجب (يستلزم [`claim_lane`] بعد قبول الخادم).
    pub fn open_lane_async(
        &self,
        target: &[u8],
        iface: &[u8],
        pages_per_dir: u8,
        bidir: bool,
    ) -> IpcResult<u64> {
        let mut req = DsdLaneMsg::open_request(target, iface, pages_per_dir, bidir)
            .ok_or(errno::EINVAL)?;
        req.flags |= DSD_LANE_FLAG_ASYNC;
        let (rep, _) = self.sess_ep.call_pod::<DsdLaneMsg, DsdLaneMsg>(&req, &[])?;
        Ok(rep.lane_id)
    }

    pub fn poll_lane_offer(&self) -> IpcResult<Option<(DsdLaneMsg, DirectLane)>> {
        let req = MsgHeader::new(DSD_OP_LANE_POLL, 0);
        let mut rx = vec![0u8; 512];
        let meta = self.sess_ep.call_raw(&req, &[], &mut rx)?;
        let hdr = parse_header(&rx[..meta.data_len])?;
        if hdr.status == errno::EAGAIN {
            close_meta_caps(&meta);
            return Ok(None);
        }
        if hdr.status < 0 {
            close_meta_caps(&meta);
            return Err(hdr.status);
        }
        let msg: DsdLaneMsg = decode_pod(&rx[..meta.data_len]).ok_or(errno::EINVAL)?;
        let lane = DirectLane::from_handoff(&msg, &meta)?;
        Ok(Some((msg, lane)))
    }

    pub fn accept_lane(&self, lane_id: u64, accept: bool) -> IpcResult<()> {
        let mut req = DsdLaneMsg::empty(DSD_OP_LANE_ACCEPT, 0);
        req.lane_id = lane_id;
        req.accepted = u8::from(accept);
        let _ = self.sess_ep.call_pod::<DsdLaneMsg, MsgHeader>(&req, &[])?;
        Ok(())
    }

    pub fn claim_lane(&self, lane_id: u64) -> IpcResult<DirectLane> {
        let mut req = DsdLaneMsg::empty(DSD_OP_LANE_CLAIM, 0);
        req.lane_id = lane_id;
        let mut rx = vec![0u8; 512];
        let meta = self.sess_ep.call_raw(&req, &[], &mut rx)?;
        let rep: DsdLaneMsg = match unpack_reply(&rx[..meta.data_len]) {
            Ok(v) => v,
            Err(code) => {
                close_meta_caps(&meta);
                return Err(code);
            }
        };
        DirectLane::from_handoff(&rep, &meta)
    }

    pub fn close_lane(&self, lane_id: u64) -> IpcResult<()> {
        let mut req = DsdLaneMsg::empty(DSD_OP_LANE_CLOSE, 0);
        req.lane_id = lane_id;
        let _ = self.sess_ep.call_pod::<DsdLaneMsg, MsgHeader>(&req, &[])?;
        Ok(())
    }
}

fn close_meta_caps(meta: &RecvMeta) {
    for i in 0..meta.cap_count {
        if let Some(c) = meta.cap(i) {
            let _ = cap_close(c);
        }
    }
}
