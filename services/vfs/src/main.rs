// SPDX-License-Identifier: LicenseRef-Custom
// Copyright (c) 2026 Qtoom & Ameen. All rights reserved.

//! # vfs — خادم نظام الملفات الافتراضي لنظام «تمرة»
//!
//! صفر صلاحيات عتادية (`Zero Hardware Caps`): يعمل فقط فوق `BOOT_FLAG_LOG_IO | BOOT_FLAG_SHM_RO`.
//! يركّب [`RamFs`] على `/` (ومنه `/etc`, `/tmp`, `/home`, `/initrd`) و[`Q4rdFs`] على `/initrd`.

#![no_std]
#![no_main]

extern crate alloc;

use alloc::boxed::Box;
use alloc::vec;
use alloc::vec::Vec;
use libtamra::boot::exit;
use libtamra::ipc::cap_close;
use libtamra::mem::ShmRegion;
use libtamra::rt::ServiceCtx;
use libtamra::waitset::Waitset;
use libtamra::{service_entry, tprintln};
use qet4_abi::errno;
use qet4_abi::syscall::MAX_IPC_DATA_BYTES;
use tamra_ipc::codec::pack_pod;
use tamra_ipc::{DirectLane, DsdClient, RegistryClient, ServerEvent, ServiceServer};
use tamra_proto::dsd::DSD_FLAG_RETAINED;
use tamra_proto::vfs::{
    MAX_VFS_IO_CHUNK, MAX_VFS_NAME, VFS_O_READ, VFS_OP_CLOSE, VFS_OP_MKDIR, VFS_OP_OPEN,
    VFS_OP_READ, VFS_OP_READDIR, VFS_OP_SEEK, VFS_OP_STAT, VFS_OP_UNLINK, VFS_OP_WRITE,
    VfsDirentMsg, VfsFdMsg, VfsPathMsg, VfsStatMsg,
};
use tamra_proto::{
    BOOT_FLAG_SHM_RO, SYS_OP_SLEEP, SYS_OP_WAKE, ServiceKind, ServiceTelemetryMsg,
    TELEMETRY_FLAG_AWAKE, TELEMETRY_FLAG_SLEEPING, decode_pod,
};
use vfs_core::{FileSystem, VfsCore};
use vfs_q4rd::Q4rdFs;
use vfs_ramfs::RamFs;

const WS_KEY_DSD_PUSH: u64 = 0x100;
const WS_KEY_LANE_BASE: u64 = 0x2000;
const WS_KEY_LIVE_BASE: u64 = 0x3000;
const MAX_VFS_LANES: usize = 8;

/// غلاف صفريّ النسخ فوق `ShmRegion` مربوط للقراءة فقط طوال عمر خادم `vfs`.
struct MappedShmRo {
    shm: ShmRegion,
    len: usize,
}

impl AsRef<[u8]> for MappedShmRo {
    fn as_ref(&self) -> &[u8] {
        let Some(addr) = self.shm.mapped_addr() else {
            return &[];
        };
        // SAFETY: `self.shm` mapped at least `self.len` readable bytes read-only for `MappedShmRo`'s lifetime.
        unsafe { core::slice::from_raw_parts(addr as *const u8, self.len) }
    }
}

struct LiveBadge {
    badge: u64,
    key: u64,
    cap_slot: u64,
}

struct VfsDirectLane {
    lane_id: u64,
    ws_key: u64,
    peer_badge: u64,
    lane: DirectLane,
}

struct VfsServerState {
    vfs: VfsCore,
    dsd: Option<DsdClient>,
    lanes: Vec<VfsDirectLane>,
    lane_rx_buf: Vec<u8>,
    lane_tx_buf: Vec<u8>,
    sleeping: bool,
    read_ops: u64,
    write_ops: u64,
    next_live_id: u64,
    live_watchers: Vec<LiveBadge>,
    io_buf: Vec<u8>,
}

impl VfsServerState {
    fn attach_liveness(&mut self, ws: &Waitset, badge: u64, cap_slot: u64) {
        if self.live_watchers.iter().any(|w| w.badge == badge) {
            let _ = cap_close(cap_slot);
            return;
        }
        let key = WS_KEY_LIVE_BASE + self.next_live_id;
        self.next_live_id = self.next_live_id.wrapping_add(1).max(1);
        if ws.add_endpoint(cap_slot, key).is_ok() {
            self.live_watchers.push(LiveBadge {
                badge,
                key,
                cap_slot,
            });
        } else {
            let _ = cap_close(cap_slot);
        }
    }

    fn handle_peer_closed(&mut self, ws: &Waitset, key: u64) {
        if let Some(idx) = self.live_watchers.iter().position(|w| w.key == key) {
            let w = self.live_watchers.swap_remove(idx);
            let _ = ws.del_endpoint(w.cap_slot);
            let _ = cap_close(w.cap_slot);
            let closed = self.vfs.close_by_badge(w.badge);
            if closed > 0 {
                tprintln!(
                    "[vfs] client exited (badge=0x{:x}) -> auto-closed {} fd(s)",
                    w.badge,
                    closed
                );
            }
        }
    }

    fn handle_request(
        &mut self,
        ws: &Waitset,
        op: u16,
        payload: &[u8],
        meta: &tamra_ipc::RecvMeta,
    ) {
        match op {
            VFS_OP_OPEN => self.handle_open(ws, payload, meta),
            VFS_OP_READ => {
                close_unused_caps(meta, 0);
                self.handle_read(payload, meta);
            }
            VFS_OP_WRITE => {
                close_unused_caps(meta, 0);
                self.handle_write(payload, meta);
            }
            VFS_OP_CLOSE => {
                close_unused_caps(meta, 0);
                self.handle_close(payload, meta);
            }
            VFS_OP_SEEK => {
                close_unused_caps(meta, 0);
                self.handle_seek(payload, meta);
            }
            VFS_OP_STAT => {
                close_unused_caps(meta, 0);
                self.handle_stat(payload, meta);
            }
            VFS_OP_READDIR => {
                close_unused_caps(meta, 0);
                self.handle_readdir(payload, meta);
            }
            VFS_OP_MKDIR => {
                close_unused_caps(meta, 0);
                self.handle_mkdir(payload, meta);
            }
            VFS_OP_UNLINK => {
                close_unused_caps(meta, 0);
                self.handle_unlink(payload, meta);
            }
            _ => {
                close_unused_caps(meta, 0);
                let _ = ServiceServer::reply_status(meta.reply_token, op, errno::ENOSYS);
            }
        }
    }

    fn handle_open(&mut self, ws: &Waitset, payload: &[u8], meta: &tamra_ipc::RecvMeta) {
        let live_cap = meta.cap(0);
        close_unused_caps(meta, 1);

        let Some(req) = decode_pod::<VfsPathMsg>(payload) else {
            if let Some(lc) = live_cap {
                let _ = cap_close(lc);
            }
            let _ = ServiceServer::reply_pod(
                meta.reply_token,
                &VfsFdMsg::with_status(VFS_OP_OPEN, 0, errno::EINVAL),
                &[],
            );
            return;
        };

        let rep = match self.vfs.open(meta.badge, req.path_bytes(), req.flags) {
            Ok(fd) => {
                if let Some(lc) = live_cap {
                    self.attach_liveness(ws, meta.badge, lc);
                }
                VfsFdMsg::new(VFS_OP_OPEN, fd, req.flags, 0, 0)
            }
            Err(code) => {
                if let Some(lc) = live_cap {
                    let _ = cap_close(lc);
                }
                VfsFdMsg::with_status(VFS_OP_OPEN, 0, code)
            }
        };
        let _ = ServiceServer::reply_pod(meta.reply_token, &rep, &[]);
    }

    fn handle_read(&mut self, payload: &[u8], meta: &tamra_ipc::RecvMeta) {
        let Some(req) = decode_pod::<VfsFdMsg>(payload) else {
            let _ = ServiceServer::reply_pod(
                meta.reply_token,
                &VfsFdMsg::with_status(VFS_OP_READ, 0, errno::EINVAL),
                &[],
            );
            return;
        };
        let want = (req.len as usize).min(MAX_VFS_IO_CHUNK);
        let explicit_off = if (req.flags & 1) != 0 {
            Some(req.offset)
        } else {
            None
        };
        let hdr_size = core::mem::size_of::<VfsFdMsg>();
        if hdr_size + want > self.io_buf.len() {
            let _ = ServiceServer::reply_pod(
                meta.reply_token,
                &VfsFdMsg::with_status(VFS_OP_READ, req.fd, errno::EMSGSIZE),
                &[],
            );
            return;
        }
        match self
            .vfs
            .read(meta.badge, req.fd, explicit_off, &mut self.io_buf[hdr_size..hdr_size + want])
        {
            Ok(n) => {
                self.read_ops += 1;
                let rep_hdr = VfsFdMsg::new(VFS_OP_READ, req.fd, 0, req.offset, n as u32);
                let _ = pack_pod(&rep_hdr, &mut self.io_buf[..hdr_size]);
                let _ = ServiceServer::reply_bytes(meta.reply_token, &self.io_buf[..hdr_size + n], &[]);
            }
            Err(code) => {
                let _ = ServiceServer::reply_pod(
                    meta.reply_token,
                    &VfsFdMsg::with_status(VFS_OP_READ, req.fd, code),
                    &[],
                );
            }
        }
    }

    fn handle_write(&mut self, payload: &[u8], meta: &tamra_ipc::RecvMeta) {
        let hdr_size = core::mem::size_of::<VfsFdMsg>();
        let Some(req) = decode_pod::<VfsFdMsg>(payload) else {
            let _ = ServiceServer::reply_pod(
                meta.reply_token,
                &VfsFdMsg::with_status(VFS_OP_WRITE, 0, errno::EINVAL),
                &[],
            );
            return;
        };
        let data_len = req.len as usize;
        if payload.len() < hdr_size + data_len || data_len > MAX_VFS_IO_CHUNK {
            let _ = ServiceServer::reply_pod(
                meta.reply_token,
                &VfsFdMsg::with_status(VFS_OP_WRITE, req.fd, errno::EINVAL),
                &[],
            );
            return;
        }
        let explicit_off = if (req.flags & 1) != 0 {
            Some(req.offset)
        } else {
            None
        };
        let rep = match self
            .vfs
            .write(meta.badge, req.fd, explicit_off, &payload[hdr_size..hdr_size + data_len])
        {
            Ok(n) => {
                self.write_ops += 1;
                VfsFdMsg::new(VFS_OP_WRITE, req.fd, 0, req.offset, n as u32)
            }
            Err(code) => VfsFdMsg::with_status(VFS_OP_WRITE, req.fd, code),
        };
        let _ = ServiceServer::reply_pod(meta.reply_token, &rep, &[]);
    }

    fn handle_close(&mut self, payload: &[u8], meta: &tamra_ipc::RecvMeta) {
        let Some(req) = decode_pod::<VfsFdMsg>(payload) else {
            let _ = ServiceServer::reply_status(meta.reply_token, VFS_OP_CLOSE, errno::EINVAL);
            return;
        };
        let status = self.vfs.close(meta.badge, req.fd).err().unwrap_or(0);
        let _ = ServiceServer::reply_status(meta.reply_token, VFS_OP_CLOSE, status);
    }

    fn handle_seek(&mut self, payload: &[u8], meta: &tamra_ipc::RecvMeta) {
        let Some(req) = decode_pod::<VfsFdMsg>(payload) else {
            let _ = ServiceServer::reply_pod(
                meta.reply_token,
                &VfsFdMsg::with_status(VFS_OP_SEEK, 0, errno::EINVAL),
                &[],
            );
            return;
        };
        let rep = match self.vfs.seek(meta.badge, req.fd, req.flags, req.offset as i64) {
            Ok(new_off) => VfsFdMsg::new(VFS_OP_SEEK, req.fd, 0, new_off, 0),
            Err(code) => VfsFdMsg::with_status(VFS_OP_SEEK, req.fd, code),
        };
        let _ = ServiceServer::reply_pod(meta.reply_token, &rep, &[]);
    }

    fn handle_stat(&self, payload: &[u8], meta: &tamra_ipc::RecvMeta) {
        let Some(req) = decode_pod::<VfsPathMsg>(payload) else {
            let _ = ServiceServer::reply_pod(meta.reply_token, &VfsStatMsg::empty(errno::EINVAL), &[]);
            return;
        };
        let rep = match self.vfs.stat(req.path_bytes()) {
            Ok(st) => {
                let mut m = VfsStatMsg::empty(0);
                m.size = st.size;
                m.kind = st.kind.to_proto_u16();
                m.read_only = u8::from(st.read_only);
                m.fs_id = st.fs_id;
                m.mode = st.mode;
                m.node_id = st.node_id;
                m
            }
            Err(code) => VfsStatMsg::empty(code),
        };
        let _ = ServiceServer::reply_pod(meta.reply_token, &rep, &[]);
    }

    fn handle_readdir(&self, payload: &[u8], meta: &tamra_ipc::RecvMeta) {
        let Some(req) = decode_pod::<VfsPathMsg>(payload) else {
            let _ = ServiceServer::reply_pod(meta.reply_token, &VfsDirentMsg::empty(errno::EINVAL), &[]);
            return;
        };
        let rep = match self.vfs.readdir(req.path_bytes(), req.flags as usize) {
            Ok(Some(ent)) => {
                let mut m = VfsDirentMsg::empty(0);
                let n = ent.name.len().min(MAX_VFS_NAME);
                m.size = ent.size;
                m.index = req.flags;
                m.kind = ent.kind.to_proto_u8();
                m.name_len = n as u8;
                m.name[..n].copy_from_slice(&ent.name[..n]);
                m
            }
            Ok(None) => VfsDirentMsg::empty(errno::ENOENT),
            Err(code) => VfsDirentMsg::empty(code),
        };
        let _ = ServiceServer::reply_pod(meta.reply_token, &rep, &[]);
    }

    fn handle_mkdir(&mut self, payload: &[u8], meta: &tamra_ipc::RecvMeta) {
        let Some(req) = decode_pod::<VfsPathMsg>(payload) else {
            let _ = ServiceServer::reply_status(meta.reply_token, VFS_OP_MKDIR, errno::EINVAL);
            return;
        };
        let status = self.vfs.mkdir(req.path_bytes()).err().unwrap_or(0);
        let _ = ServiceServer::reply_status(meta.reply_token, VFS_OP_MKDIR, status);
    }

    fn handle_unlink(&mut self, payload: &[u8], meta: &tamra_ipc::RecvMeta) {
        let Some(req) = decode_pod::<VfsPathMsg>(payload) else {
            let _ = ServiceServer::reply_status(meta.reply_token, VFS_OP_UNLINK, errno::EINVAL);
            return;
        };
        let status = self.vfs.unlink(req.path_bytes()).err().unwrap_or(0);
        let _ = ServiceServer::reply_status(meta.reply_token, VFS_OP_UNLINK, status);
    }

    fn handle_inspect(&self, meta: &tamra_ipc::RecvMeta) {
        let mut tel = ServiceTelemetryMsg::empty(ServiceKind::Vfs as u16, 0);
        tel.power_flags = if self.sleeping {
            TELEMETRY_FLAG_SLEEPING
        } else {
            TELEMETRY_FLAG_AWAKE
        };
        tel.active_objects = self.vfs.open_fds() as u32;
        tel.metric_aux = ((self.vfs.mount_count() as u32) << 16) | (self.vfs.total_nodes() as u32 & 0xFFFF);
        tel.ops_count = self.read_ops;
        tel.secondary_count = self.write_ops;
        let _ = ServiceServer::reply_pod(meta.reply_token, &tel, &[]);
    }

    fn handle_sleep_wake(&mut self, sleeping: bool, meta: &tamra_ipc::RecvMeta) {
        self.sleeping = sleeping;
        let op = if sleeping { SYS_OP_SLEEP } else { SYS_OP_WAKE };
        let _ = ServiceServer::reply_status(meta.reply_token, op, 0);
    }

    fn read_file_oneshot(&mut self, badge: u64, path: &[u8]) -> Result<usize, i64> {
        let fd = self.vfs.open(badge, path, VFS_O_READ)?;
        let cap = self.lane_tx_buf.len();
        let res = self.vfs.read(badge, fd, Some(0), &mut self.lane_tx_buf[..cap]);
        let _ = self.vfs.close(badge, fd);
        let n = res?;
        self.read_ops = self.read_ops.saturating_add(1);
        Ok(n)
    }

    fn poll_dsd_offers(&mut self, ws: &Waitset) {
        let mut accepted_indices: Vec<usize> = Vec::new();
        {
            let Some(ref dsd) = self.dsd else {
                return;
            };
            dsd.drain_push_bell();
            while let Ok(Some((offer, lane))) = dsd.poll_lane_offer() {
                if self.lanes.len() >= MAX_VFS_LANES {
                    let _ = dsd.accept_lane(offer.lane_id, false);
                    drop(lane);
                    continue;
                }
                if dsd.accept_lane(offer.lane_id, true).is_err() {
                    drop(lane);
                    continue;
                }
                let ws_key = WS_KEY_LANE_BASE + offer.lane_id;
                if ws.add_endpoint(lane.bell_rx_cap(), ws_key).is_err() {
                    let _ = dsd.close_lane(offer.lane_id);
                    drop(lane);
                    continue;
                }
                tprintln!(
                    "[vfs] DSD accepted DirectLane#{} (peer_badge=0x{:x}, pages={})",
                    offer.lane_id,
                    offer.peer_badge,
                    offer.pages_per_dir
                );
                let idx = self.lanes.len();
                self.lanes.push(VfsDirectLane {
                    lane_id: offer.lane_id,
                    ws_key,
                    peer_badge: offer.peer_badge,
                    lane,
                });
                accepted_indices.push(idx);
            }
        }
        for idx in accepted_indices.into_iter().rev() {
            if idx < self.lanes.len() {
                self.process_lane(ws, idx);
            }
        }
    }

    fn close_lane_at(&mut self, ws: &Waitset, idx: usize) {
        if idx >= self.lanes.len() {
            return;
        }
        let item = self.lanes.swap_remove(idx);
        let _ = ws.del_endpoint(item.lane.bell_rx_cap());
        drop(item.lane);
        if let Some(ref dsd) = self.dsd {
            let _ = dsd.close_lane(item.lane_id);
        }
        tprintln!("[vfs] DSD DirectLane#{} closed cleanly", item.lane_id);
    }

    fn close_lane_by_key(&mut self, ws: &Waitset, key: u64) {
        if let Some(idx) = self.lanes.iter().position(|l| l.ws_key == key) {
            self.close_lane_at(ws, idx);
        }
    }

    fn process_lane_by_key(&mut self, ws: &Waitset, key: u64) {
        if let Some(idx) = self.lanes.iter().position(|l| l.ws_key == key) {
            self.process_lane(ws, idx);
        }
    }

    fn process_lane(&mut self, ws: &Waitset, idx: usize) {
        self.lanes[idx].lane.drain_bell();
        let lane_id = self.lanes[idx].lane_id;
        let peer_badge = self.lanes[idx].peer_badge;
        let mut closed = false;

        loop {
            loop {
                let hdr_opt = match self.lanes[idx].lane.recv_frame(&mut self.lane_rx_buf) {
                    Ok(v) => v,
                    Err(_) => {
                        closed = true;
                        break;
                    }
                };
                let Some(hdr) = hdr_opt else {
                    break;
                };
                if hdr.op == VFS_OP_READ {
                    let plen = (hdr.len as usize).min(self.lane_rx_buf.len());
                    let path_copy: Vec<u8> = self.lane_rx_buf[..plen].to_vec();
                    match self.read_file_oneshot(peer_badge, &path_copy) {
                        Ok(n) => {
                            let path_str = core::str::from_utf8(&path_copy).unwrap_or("?");
                            let preview_raw = core::str::from_utf8(&self.lane_tx_buf[..n]).unwrap_or("<bin>");
                            let preview = preview_raw.trim_end_matches('\n');
                            tprintln!(
                                "[vfs] DirectLane#{} (badge=0x{:x}) rx path='{}' -> tx {}B '{}'",
                                lane_id,
                                peer_badge,
                                path_str,
                                n,
                                preview
                            );
                            let _ = self.lanes[idx].lane.send_frame(
                                VFS_OP_READ,
                                hdr.flags,
                                &self.lane_tx_buf[..n],
                            );
                        }
                        Err(code) => {
                            let _ = self.lanes[idx].lane.send_frame(VFS_OP_READ, code as u32, &[]);
                        }
                    }
                } else {
                    let _ = self.lanes[idx].lane.send_frame(hdr.op, errno::ENOSYS as u32, &[]);
                }
            }

            if closed {
                break;
            }
            let Some(rx) = self.lanes[idx].lane.rx_ring() else {
                closed = true;
                break;
            };
            if rx.is_producer_closed() {
                closed = true;
                break;
            }
            if rx.arm_bell_if_empty() {
                break;
            }
        }

        if closed {
            self.close_lane_at(ws, idx);
        }
    }
}

fn close_unused_caps(meta: &tamra_ipc::RecvMeta, keep_from: usize) {
    for i in keep_from..meta.cap_count {
        if let Some(c) = meta.cap(i) {
            let _ = cap_close(c);
        }
    }
}

fn build_root_ramfs() -> RamFs {
    let mut ram = RamFs::new(1);
    let _ = ram.mkdir(b"/etc");
    let _ = ram.seed_file(b"/etc/hostname", b"tamra\n");
    let _ = ram.seed_file(
        b"/etc/os-release",
        b"NAME=Tamra OS\nVERSION=0.1\nKERNEL=Qet4 ABI v10\n",
    );
    let _ = ram.mkdir(b"/tmp");
    let _ = ram.mkdir(b"/home");
    let _ = ram.mkdir(b"/initrd");
    ram
}

fn vfs_main(ctx: &ServiceCtx) -> ! {
    tprintln!("[vfs] starting pid={} flags=0x{:x}", ctx.self_pid, ctx.flags);
    let reg = RegistryClient::from_ctx(ctx).unwrap_or_else(|e| {
        tprintln!("[vfs] FATAL: RegistryClient::from_ctx failed ({})", e);
        exit(1);
    });

    let mut core = VfsCore::new();
    let ram = build_root_ramfs();
    if let Err(e) = core.mount(b"/", Box::new(ram)) {
        tprintln!("[vfs] FATAL: mount('/') failed ({})", e);
        exit(2);
    }

    let mut initrd_mounted = false;
    if (ctx.flags & BOOT_FLAG_SHM_RO) != 0 {
        match reg.fetch_initrd_shm() {
            Ok((mut shm, len)) => {
                if let Err(e) = shm.map_all(false) {
                    tprintln!("[vfs] WARN: initrd shm.map_all(RO) failed ({})", e);
                } else {
                    let backing = MappedShmRo { shm, len };
                    if let Some(q4fs) = Q4rdFs::from_backing(2, backing) {
                        if core.mount(b"/initrd", Box::new(q4fs)).is_ok() {
                            initrd_mounted = true;
                        }
                    } else {
                        tprintln!("[vfs] WARN: invalid Q4RD header in initrd SHM ({}B)", len);
                    }
                }
            }
            Err(e) => {
                tprintln!("[vfs] WARN: fetch_initrd_shm failed ({})", e);
            }
        }
    }

    let dsd = match DsdClient::connect(&reg, ServiceKind::Vfs) {
        Ok(client) => {
            let _ = client.register_node(ServiceKind::Vfs, b"vfs", b"tamra.vfs.v1", 0);
            let _ = client.publish(b"vfs.status", b"ramfs+q4rd ready", DSD_FLAG_RETAINED);
            Some(client)
        }
        Err(e) => {
            tprintln!("[vfs] WARN: DsdClient connect failed ({})", e);
            None
        }
    };

    let mut server = ServiceServer::publish(&reg, b"vfs", ServiceKind::Vfs).unwrap_or_else(|e| {
        tprintln!("[vfs] FATAL: ServiceServer::publish('vfs') failed ({})", e);
        exit(3);
    });
    let ws = *server.waitset();

    let mut state = VfsServerState {
        vfs: core,
        dsd,
        lanes: Vec::new(),
        lane_rx_buf: vec![0u8; 512],
        lane_tx_buf: vec![0u8; 512],
        sleeping: false,
        read_ops: 0,
        write_ops: 0,
        next_live_id: 1,
        live_watchers: Vec::new(),
        io_buf: vec![0u8; MAX_IPC_DATA_BYTES],
    };

    if let Some(ref client) = state.dsd {
        if ws.add_endpoint(client.push_cap(), WS_KEY_DSD_PUSH).is_ok() {
            state.poll_dsd_offers(&ws);
        }
    }

    tprintln!(
        "[vfs] service 'vfs' Ready (mounts={}, nodes={}, initrd_ro={}, dsd={})",
        state.vfs.mount_count(),
        state.vfs.total_nodes(),
        initrd_mounted,
        state.dsd.is_some()
    );

    loop {
        let keep_running = match server.dispatch_once(0, |ev| match ev {
            ServerEvent::Request {
                op,
                payload,
                meta,
                ..
            } => state.handle_request(&ws, op, payload, &meta),
            ServerEvent::EndpointReadable { key, .. } => {
                if key == WS_KEY_DSD_PUSH {
                    state.poll_dsd_offers(&ws);
                } else if key >= WS_KEY_LANE_BASE && key < WS_KEY_LIVE_BASE {
                    state.process_lane_by_key(&ws, key);
                }
            }
            ServerEvent::Inspect { meta } => state.handle_inspect(&meta),
            ServerEvent::Sleep { meta } => state.handle_sleep_wake(true, &meta),
            ServerEvent::Wake { meta } => state.handle_sleep_wake(false, &meta),
            ServerEvent::PeerClosed { key, .. } => {
                if key >= WS_KEY_LANE_BASE && key < WS_KEY_LIVE_BASE {
                    state.close_lane_by_key(&ws, key);
                } else if key >= WS_KEY_LIVE_BASE {
                    state.handle_peer_closed(&ws, key);
                }
            }
            ServerEvent::Shutdown => {
                tprintln!("[vfs] supervisor shutdown received");
            }
            _ => {}
        }) {
            Ok(cont) => cont,
            Err(e) => {
                tprintln!("[vfs] Waitset error ({})", e);
                exit(4);
            }
        };
        if !keep_running {
            break;
        }
    }

    exit(0)
}

service_entry!(vfs_main);
