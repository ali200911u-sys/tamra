// SPDX-License-Identifier: LicenseRef-Custom
// Copyright (c) 2026 Qtoom & Ameen. All rights reserved.

//! واجهة العميل (`ServiceClient` و`RegistryClient`) للاتصال بالخدمات عبر [`init`].

use alloc::vec;
use libtamra::boot::sleep_ns;
use libtamra::ipc::{Endpoint, RecvMeta};
use libtamra::rt::ServiceCtx;
use qet4_abi::errno;
use qet4_abi::syscall::{CAP_GRANT, CAP_WRITE, MAX_IPC_DATA_BYTES};
use tamra_proto::{
    MsgHeader, REG_OP_LIST_COUNT, REG_OP_LOOKUP, REG_OP_MANAGED_COUNT, REG_OP_MANAGED_GET,
    REG_OP_PING, REG_OP_READY, REG_OP_REGISTER, REG_OP_RESTART, REG_OP_START, REG_OP_STATUS,
    REG_OP_STOP, RegistryNameMsg, RegistryReplyMsg, RegistryStatusMsg, SYS_OP_INSPECT,
    SYS_OP_SLEEP, SYS_OP_WAKE, ServiceKind, ServiceTelemetryMsg, decode_pod,
};

use crate::codec::{IpcResult, pack_pod, parse_header, unpack_reply};

/// عميل موحّد لأي خدمة مسجلة عبر `EndpointObj`.
pub struct ServiceClient {
    ep: Endpoint,
    peer_pid: u64,
    badge: u64,
}

impl ServiceClient {
    pub const fn new(ep: Endpoint, peer_pid: u64, badge: u64) -> Self {
        Self { ep, peer_pid, badge }
    }

    pub const fn peer_pid(&self) -> u64 {
        self.peer_pid
    }

    pub const fn badge(&self) -> u64 {
        self.badge
    }

    pub const fn endpoint(&self) -> &Endpoint {
        &self.ep
    }

    pub fn into_endpoint(self) -> Endpoint {
        self.ep
    }

    pub fn send_bytes(&self, req: &[u8], caps: &[u64]) -> IpcResult<()> {
        self.ep.send(req, caps)
    }

    pub fn send_pod<Req: Copy>(&self, req: &Req, caps: &[u64]) -> IpcResult<()> {
        let mut tx = [0u8; 512];
        let n = pack_pod(req, &mut tx)?;
        self.ep.send(&tx[..n], caps)
    }

    pub fn call_bytes(
        &self,
        req: &[u8],
        caps: &[u64],
        resp_buf: &mut [u8],
    ) -> IpcResult<RecvMeta> {
        self.ep.call(req, caps, resp_buf)
    }

    pub fn call_pod<Req: Copy, Resp: Copy>(
        &self,
        req: &Req,
        caps: &[u64],
    ) -> IpcResult<(Resp, RecvMeta)> {
        let mut tx = [0u8; 512];
        let n = pack_pod(req, &mut tx)?;
        let mut rx = vec![0u8; MAX_IPC_DATA_BYTES];
        let meta = self.ep.call(&tx[..n], caps, &mut rx)?;
        let resp: Resp = unpack_reply(&rx[..meta.data_len])?;
        Ok((resp, meta))
    }

    /// نداء متوقع الرد على [`MsgHeader`] فقط دون التحقق الإيجابي من `status` عند الحاجة.
    pub fn call_raw<Req: Copy>(&self, req: &Req, caps: &[u64], rx: &mut [u8]) -> IpcResult<RecvMeta> {
        let mut tx = [0u8; 512];
        let n = pack_pod(req, &mut tx)?;
        self.ep.call(&tx[..n], caps, rx)
    }

    /// طلب تقرير القياس الداخلي القياسي (`SYS_OP_INSPECT`) من الخدمة.
    pub fn inspect(&self) -> IpcResult<ServiceTelemetryMsg> {
        let req = MsgHeader::new(SYS_OP_INSPECT, 0);
        let (rep, _) = self.call_pod::<MsgHeader, ServiceTelemetryMsg>(&req, &[])?;
        Ok(rep)
    }

    /// أمر إداري بتنويم الخدمة (`SYS_OP_SLEEP` — محصور بشارة إدارية).
    pub fn sleep(&self) -> IpcResult<MsgHeader> {
        let req = MsgHeader::new(SYS_OP_SLEEP, 0);
        let (rep, _) = self.call_pod::<MsgHeader, MsgHeader>(&req, &[])?;
        Ok(rep)
    }

    /// أمر إداري بإيقاظ الخدمة (`SYS_OP_WAKE` — محصور بشارة إدارية).
    pub fn wake(&self) -> IpcResult<MsgHeader> {
        let req = MsgHeader::new(SYS_OP_WAKE, 0);
        let (rep, _) = self.call_pod::<MsgHeader, MsgHeader>(&req, &[])?;
        Ok(rep)
    }
}

/// قناة التواصل الرسمية بين أي خدمة/تطبيق وبين مدير الخدمات [`init`].
pub struct RegistryClient {
    reg_cap: u64,
}

impl RegistryClient {
    pub const fn from_cap(reg_cap: u64) -> Self {
        Self { reg_cap }
    }

    pub fn from_ctx(ctx: &ServiceCtx) -> IpcResult<Self> {
        if ctx.registry_ep_cap == u64::MAX {
            return Err(errno::EBADF);
        }
        Ok(Self {
            reg_cap: ctx.registry_ep_cap,
        })
    }

    fn call_reg<Req: Copy, Resp: Copy>(&self, req: &Req, caps: &[u64]) -> IpcResult<(Resp, RecvMeta)> {
        let mut tx = [0u8; 256];
        let n = pack_pod(req, &mut tx)?;
        let mut rx = vec![0u8; 512];
        // Borrow handle without closing `self.reg_cap` on temporary `Endpoint`.
        let tmp = Endpoint::from_raw(self.reg_cap);
        let res = tmp.call(&tx[..n], caps, &mut rx);
        let _ = tmp.into_raw();
        let meta = res?;
        let resp: Resp = unpack_reply(&rx[..meta.data_len])?;
        Ok((resp, meta))
    }

    pub fn ping(&self) -> IpcResult<RegistryReplyMsg> {
        let req = MsgHeader::new(REG_OP_PING, 0);
        let (rep, _) = self.call_reg::<MsgHeader, RegistryReplyMsg>(&req, &[])?;
        Ok(rep)
    }

    /// تسجيل نقطة نهاية عامة في دليل `init` ليتمكن العملاء من الاتصال بها.
    pub fn register(&self, name: &[u8], kind: ServiceKind, service_ep: &Endpoint) -> IpcResult<RegistryReplyMsg> {
        let req = RegistryNameMsg::new(REG_OP_REGISTER, kind, name).ok_or(errno::EINVAL)?;
        let mint_cap = service_ep.mint_self(CAP_WRITE | CAP_GRANT, 0)?;
        let slot = mint_cap.cap_slot();
        let res = self.call_reg::<RegistryNameMsg, RegistryReplyMsg>(&req, &[slot]);
        drop(mint_cap);
        let (rep, _) = res?;
        Ok(rep)
    }

    /// إعلام مدير الخدمات بأن الخدمة أكملت تهيئتها وأصبحت جاهزة (`ServiceState::Ready`).
    pub fn mark_ready(&self, name: &[u8], kind: ServiceKind) -> IpcResult<RegistryReplyMsg> {
        let req = RegistryNameMsg::new(REG_OP_READY, kind, name).ok_or(errno::EINVAL)?;
        let (rep, _) = self.call_reg::<RegistryNameMsg, RegistryReplyMsg>(&req, &[])?;
        Ok(rep)
    }

    /// استعلام عن خدمة والاتصال بها عبر استلام مقبض `EndpointObj` مخصّص وموسوم بشارة.
    pub fn connect(&self, name: &[u8]) -> IpcResult<ServiceClient> {
        let req = RegistryNameMsg::new(REG_OP_LOOKUP, ServiceKind::App, name).ok_or(errno::EINVAL)?;
        let (rep, meta) = self.call_reg::<RegistryNameMsg, RegistryReplyMsg>(&req, &[])?;
        let cap_slot = meta.cap(0).ok_or(errno::EBADF)?;
        Ok(ServiceClient::new(Endpoint::from_raw(cap_slot), rep.pid, rep.badge))
    }

    /// انتظار توفر خدمة وتسجيلها (مع إيقاظ خدمات `OnDemand` تلقائياً) ضمن مهلة زمنية.
    pub fn wait_connect(&self, name: &[u8], timeout_ms: u64) -> IpcResult<ServiceClient> {
        let start = libtamra::boot::monotonic_ns();
        let deadline = start.saturating_add(timeout_ms.saturating_mul(1_000_000));
        loop {
            match self.connect(name) {
                Ok(cli) => return Ok(cli),
                Err(code) if code == errno::ENOENT || code == errno::EAGAIN => {
                    if libtamra::boot::monotonic_ns() >= deadline {
                        return Err(errno::ETIMEDOUT);
                    }
                    sleep_ns(2_000_000);
                }
                Err(e) => return Err(e),
            }
        }
    }

    pub fn list_count(&self) -> IpcResult<usize> {
        let req = MsgHeader::new(REG_OP_LIST_COUNT, 0);
        let (rep, _) = self.call_reg::<MsgHeader, RegistryReplyMsg>(&req, &[])?;
        Ok(rep.count_or_extra as usize)
    }

    /// تعداد كافة الخدمات المُدارة في `init` (النشطة، المتوقفة، و`OnDemand`).
    pub fn managed_count(&self) -> IpcResult<usize> {
        let req = MsgHeader::new(REG_OP_MANAGED_COUNT, 0);
        let (rep, _) = self.call_reg::<MsgHeader, RegistryReplyMsg>(&req, &[])?;
        Ok(rep.count_or_extra as usize)
    }

    /// استرجاع بطاقة الحالة الكاملة للخدمة المُدارة رقم `idx`.
    pub fn managed_get(&self, idx: usize) -> IpcResult<RegistryStatusMsg> {
        let mut req = RegistryReplyMsg::empty(REG_OP_MANAGED_GET, 0);
        req.count_or_extra = idx as u64;
        let (rep, _) = self.call_reg::<RegistryReplyMsg, RegistryStatusMsg>(&req, &[])?;
        Ok(rep)
    }

    pub fn query_status(&self, name: &[u8]) -> IpcResult<RegistryStatusMsg> {
        let req = RegistryNameMsg::new(REG_OP_STATUS, ServiceKind::App, name).ok_or(errno::EINVAL)?;
        let (rep, _) = self.call_reg::<RegistryNameMsg, RegistryStatusMsg>(&req, &[])?;
        Ok(rep)
    }

    fn control(&self, op: u16, name: &[u8]) -> IpcResult<RegistryReplyMsg> {
        let req = RegistryNameMsg::new(op, ServiceKind::App, name).ok_or(errno::EINVAL)?;
        let (rep, _) = self.call_reg::<RegistryNameMsg, RegistryReplyMsg>(&req, &[])?;
        Ok(rep)
    }

    pub fn start_service(&self, name: &[u8]) -> IpcResult<RegistryReplyMsg> {
        self.control(REG_OP_START, name)
    }

    pub fn stop_service(&self, name: &[u8]) -> IpcResult<RegistryReplyMsg> {
        self.control(REG_OP_STOP, name)
    }

    pub fn restart_service(&self, name: &[u8]) -> IpcResult<RegistryReplyMsg> {
        self.control(REG_OP_RESTART, name)
    }

    /// استلام نسخة `SHM` للقراءة فقط لأرشيف `Q4RD` (محصور بالخدمات التي تحمل `BOOT_FLAG_SHM_RO`).
    pub fn fetch_initrd_shm(&self) -> IpcResult<(libtamra::mem::ShmRegion, usize)> {
        let req = MsgHeader::new(tamra_proto::REG_OP_GET_INITRD, 0);
        let (rep, meta) = self.call_reg::<MsgHeader, RegistryReplyMsg>(&req, &[])?;
        let slot = meta.cap(0).ok_or(errno::EBADF)?;
        Ok((libtamra::mem::ShmRegion::from_cap(slot), rep.count_or_extra as usize))
    }

    /// مساعد قراءة ترويسة من بافر الرد دون اشتراط `status >= 0`
    pub fn inspect_status(rx: &[u8]) -> IpcResult<MsgHeader> {
        let hdr = parse_header(rx)?;
        if let Some(full) = decode_pod::<MsgHeader>(rx) {
            return Ok(full);
        }
        Ok(hdr)
    }
}
