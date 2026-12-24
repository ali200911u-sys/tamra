// SPDX-License-Identifier: LicenseRef-Custom
// Copyright (c) 2026 Qtoom & Ameen. All rights reserved.

//! # display — خادم العرض والأسطح والتركيب لنظام «تمرة»
//!
//! صلاحيته العتادية الحصرية: `DeviceMap(fb_phys)` فقط (دون لمس الإدخال أو القرص أو الملفات).
//! يربط الكريتات النقية [`display_fb`] و[`display_gfx`] و[`display_comp`] مع [`tamra_ipc`].

#![no_std]
#![no_main]

extern crate alloc;

mod fb_hw;

use alloc::vec::Vec;
use core::fmt::Write as _;
use display_comp::{Compositor, MAX_TOTAL_SURFACES};
use display_fb::Backbuffer;
use fb_hw::HwFramebuffer;
use libtamra::boot::exit;
use libtamra::ipc::cap_close;
use libtamra::mem::ShmRegion;
use libtamra::rt::ServiceCtx;
use libtamra::waitset::Waitset;
use libtamra::{service_entry, tprintln};
use qet4_abi::errno;
use qet4_abi::layout::PAGE_SIZE;
use tamra_ipc::{RegistryClient, ServerEvent, ServiceServer};
use tamra_proto::display::{
    DISPLAY_OP_COMMIT_RECT, DISPLAY_OP_CREATE_SURFACE, DISPLAY_OP_DESTROY_SURFACE,
    DISPLAY_OP_GET_INFO, DISPLAY_OP_SET_CURSOR, DISPLAY_OP_SET_PROPS, DisplayInfoMsg,
    SURFACE_FLAG_VISIBLE, SurfacePropsMsg, SurfaceRectMsg,
};
use tamra_proto::{
    BOOT_FLAG_FB_CAP, SYS_OP_SLEEP, SYS_OP_WAKE, ServiceKind, ServiceTelemetryMsg,
    TELEMETRY_FLAG_AWAKE, TELEMETRY_FLAG_SLEEPING, decode_pod,
};

const WS_KEY_LIVENESS_BASE: u64 = 0x2000;

struct SurfaceBacking {
    surface_id: u32,
    shm: ShmRegion,
    pixel_count: usize,
    live_ep_cap: Option<u64>,
}

impl SurfaceBacking {
    fn pixels(&self) -> &[u32] {
        let Some(addr) = self.shm.mapped_addr() else {
            return &[];
        };
        // SAFETY: `self.shm` mapped `[addr..+pixel_count*4]` read-only for the lifetime of `SurfaceBacking`.
        unsafe { core::slice::from_raw_parts(addr as *const u32, self.pixel_count) }
    }
}

struct DisplayServerState {
    hw: HwFramebuffer,
    bb: Backbuffer,
    comp: Compositor,
    backings: Vec<SurfaceBacking>,
    ops_count: u64,
    present_count: u64,
}

impl DisplayServerState {
    fn present_dirty(&mut self) -> usize {
        let backings = &self.backings;
        if let Some(dirty) = self.comp.compose(&mut self.bb, |id| {
            backings
                .iter()
                .find(|b| b.surface_id == id)
                .map(|b| b.pixels())
        }) {
            self.present_count += 1;
            return self.bb.present_rect(&mut self.hw, dirty);
        }
        0
    }

    fn handle_inspect(&mut self, meta: &tamra_ipc::RecvMeta) {
        let mut tel = ServiceTelemetryMsg::empty(ServiceKind::Display as u16, 0);
        tel.power_flags = if self.comp.is_sleeping() {
            TELEMETRY_FLAG_SLEEPING
        } else {
            TELEMETRY_FLAG_AWAKE
        };
        tel.active_objects = self.comp.surface_count() as u32;
        tel.metric_aux = (self.hw.width() << 16) | (self.hw.height() & 0xFFFF);
        tel.ops_count = self.ops_count;
        tel.secondary_count = self.present_count;
        let _ = ServiceServer::reply_pod(meta.reply_token, &tel, &[]);
    }

    fn handle_sleep_wake(&mut self, sleeping: bool, meta: &tamra_ipc::RecvMeta) {
        self.comp.set_sleeping(sleeping);
        let px = self.present_dirty();
        let op = if sleeping { SYS_OP_SLEEP } else { SYS_OP_WAKE };
        tprintln!(
            "[display] power transition -> {} (present={}px, badge=0x{:x})",
            if sleeping { "SLEEP" } else { "WAKE" },
            px,
            meta.badge
        );
        let _ = ServiceServer::reply_status(meta.reply_token, op, 0);
    }

    fn find_backing_idx(&self, surface_id: u32) -> Option<usize> {
        self.backings.iter().position(|b| b.surface_id == surface_id)
    }

    fn handle_request(
        &mut self,
        ws: &Waitset,
        op: u16,
        payload: &[u8],
        meta: &tamra_ipc::RecvMeta,
    ) {
        self.ops_count += 1;
        match op {
            DISPLAY_OP_GET_INFO => {
                let info = self.hw.info();
                let mut rep = DisplayInfoMsg::empty(0);
                rep.width = info.width;
                rep.height = info.height;
                rep.pitch = info.pitch;
                rep.format = info.fmt;
                let _ = ServiceServer::reply_pod(meta.reply_token, &rep, &[]);
            }
            DISPLAY_OP_CREATE_SURFACE => {
                self.handle_create_surface(ws, payload, meta);
            }
            DISPLAY_OP_SET_PROPS => {
                self.handle_set_props(payload, meta);
            }
            DISPLAY_OP_COMMIT_RECT => {
                self.handle_commit_rect(payload, meta);
            }
            DISPLAY_OP_DESTROY_SURFACE => {
                self.handle_destroy_surface(ws, payload, meta);
            }
            DISPLAY_OP_SET_CURSOR => {
                let Some(req) = decode_pod::<SurfacePropsMsg>(payload) else {
                    let _ = ServiceServer::reply_status(meta.reply_token, op, errno::EINVAL);
                    return;
                };
                self.comp
                    .set_cursor(req.x, req.y, (req.flags & SURFACE_FLAG_VISIBLE) != 0);
                let _ = self.present_dirty();
                let _ = ServiceServer::reply_pod(
                    meta.reply_token,
                    &SurfacePropsMsg::with_status(op, 0, 0),
                    &[],
                );
            }
            _ => {
                close_unused_caps(meta, 0);
                let _ = ServiceServer::reply_status(meta.reply_token, op, errno::ENOSYS);
            }
        }
    }

    fn handle_create_surface(
        &mut self,
        ws: &Waitset,
        payload: &[u8],
        meta: &tamra_ipc::RecvMeta,
    ) {
        let Some(req) = decode_pod::<SurfacePropsMsg>(payload) else {
            close_unused_caps(meta, 0);
            let _ = ServiceServer::reply_pod(
                meta.reply_token,
                &SurfacePropsMsg::with_status(DISPLAY_OP_CREATE_SURFACE, 0, errno::EINVAL),
                &[],
            );
            return;
        };

        let Some(shm_cap) = meta.cap(0) else {
            close_unused_caps(meta, 0);
            let _ = ServiceServer::reply_pod(
                meta.reply_token,
                &SurfacePropsMsg::with_status(DISPLAY_OP_CREATE_SURFACE, 0, errno::EBADF),
                &[],
            );
            return;
        };
        let live_cap_opt = meta.cap(1);
        close_unused_caps(meta, 2);

        let mut shm = ShmRegion::from_cap(shm_cap);
        let Some(pixel_count) = (req.width as usize).checked_mul(req.height as usize) else {
            if let Some(lc) = live_cap_opt {
                let _ = cap_close(lc);
            }
            let _ = ServiceServer::reply_pod(
                meta.reply_token,
                &SurfacePropsMsg::with_status(DISPLAY_OP_CREATE_SURFACE, 0, errno::EINVAL),
                &[],
            );
            return;
        };
        if self.backings.len() >= MAX_TOTAL_SURFACES || pixel_count == 0 {
            if let Some(lc) = live_cap_opt {
                let _ = cap_close(lc);
            }
            let _ = ServiceServer::reply_pod(
                meta.reply_token,
                &SurfacePropsMsg::with_status(
                    DISPLAY_OP_CREATE_SURFACE,
                    0,
                    if pixel_count == 0 { errno::EINVAL } else { errno::ENOSPC },
                ),
                &[],
            );
            return;
        }

        let Some(byte_len) = pixel_count.checked_mul(4) else {
            if let Some(lc) = live_cap_opt {
                let _ = cap_close(lc);
            }
            let _ = ServiceServer::reply_pod(
                meta.reply_token,
                &SurfacePropsMsg::with_status(DISPLAY_OP_CREATE_SURFACE, 0, errno::ERANGE),
                &[],
            );
            return;
        };
        let need_pages = ((byte_len as u64).saturating_add(PAGE_SIZE - 1)) / PAGE_SIZE;

        // التحقق المسبق عبر Compositor قبل ربط الـ SHM في فضاء العرض
        let surf_id = match self.comp.create_surface(
            meta.badge,
            req.x,
            req.y,
            req.width,
            req.height,
            req.flags,
        ) {
            Ok(id) => id,
            Err(code) => {
                if let Some(lc) = live_cap_opt {
                    let _ = cap_close(lc);
                }
                let _ = ServiceServer::reply_pod(
                    meta.reply_token,
                    &SurfacePropsMsg::with_status(DISPLAY_OP_CREATE_SURFACE, 0, code),
                    &[],
                );
                return;
            }
        };

        // ربط ذاكرة السطح للقراءة فقط (`CAP_READ`, `writable = false`)
        if let Err(code) = shm.map_range(false, 0, need_pages) {
            let _ = self.comp.remove_by_id_unchecked(surf_id);
            if let Some(lc) = live_cap_opt {
                let _ = cap_close(lc);
            }
            let _ = ServiceServer::reply_pod(
                meta.reply_token,
                &SurfacePropsMsg::with_status(DISPLAY_OP_CREATE_SURFACE, 0, code),
                &[],
            );
            return;
        }

        let attached_live = if let Some(lc) = live_cap_opt {
            let key = WS_KEY_LIVENESS_BASE + surf_id as u64;
            if ws.add_endpoint(lc, key).is_ok() {
                Some(lc)
            } else {
                let _ = cap_close(lc);
                None
            }
        } else {
            None
        };

        self.backings.push(SurfaceBacking {
            surface_id: surf_id,
            shm,
            pixel_count,
            live_ep_cap: attached_live,
        });

        let blitted = self.present_dirty();
        tprintln!(
            "[display] surface #{} created ({}x{}@{}pg, badge=0x{:x}, blitted={}px)",
            surf_id,
            req.width,
            req.height,
            need_pages,
            meta.badge,
            blitted
        );

        let mut rep = SurfacePropsMsg::with_status(DISPLAY_OP_CREATE_SURFACE, surf_id, 0);
        rep.width = req.width;
        rep.height = req.height;
        rep.x = req.x;
        rep.y = req.y;
        rep.flags = req.flags;
        let _ = ServiceServer::reply_pod(meta.reply_token, &rep, &[]);
    }

    fn handle_set_props(&mut self, payload: &[u8], meta: &tamra_ipc::RecvMeta) {
        close_unused_caps(meta, 0);
        let Some(req) = decode_pod::<SurfacePropsMsg>(payload) else {
            let _ = ServiceServer::reply_pod(
                meta.reply_token,
                &SurfacePropsMsg::with_status(DISPLAY_OP_SET_PROPS, 0, errno::EINVAL),
                &[],
            );
            return;
        };
        let status = match self
            .comp
            .set_props(meta.badge, req.surface_id, req.x, req.y, req.flags)
        {
            Ok(()) => {
                let _ = self.present_dirty();
                0
            }
            Err(code) => code,
        };
        let _ = ServiceServer::reply_pod(
            meta.reply_token,
            &SurfacePropsMsg::with_status(DISPLAY_OP_SET_PROPS, req.surface_id, status),
            &[],
        );
    }

    fn handle_commit_rect(&mut self, payload: &[u8], meta: &tamra_ipc::RecvMeta) {
        close_unused_caps(meta, 0);
        let Some(req) = decode_pod::<SurfaceRectMsg>(payload) else {
            let _ = ServiceServer::reply_status(meta.reply_token, DISPLAY_OP_COMMIT_RECT, errno::EINVAL);
            return;
        };
        let status = match self.comp.commit_rect(
            meta.badge,
            req.surface_id,
            req.x,
            req.y,
            req.w,
            req.h,
        ) {
            Ok(()) => {
                let _ = self.present_dirty();
                0
            }
            Err(code) => code,
        };
        let _ = ServiceServer::reply_status(meta.reply_token, DISPLAY_OP_COMMIT_RECT, status);
    }

    fn handle_destroy_surface(
        &mut self,
        ws: &Waitset,
        payload: &[u8],
        meta: &tamra_ipc::RecvMeta,
    ) {
        close_unused_caps(meta, 0);
        let Some(req) = decode_pod::<SurfacePropsMsg>(payload) else {
            let _ = ServiceServer::reply_pod(
                meta.reply_token,
                &SurfacePropsMsg::with_status(DISPLAY_OP_DESTROY_SURFACE, 0, errno::EINVAL),
                &[],
            );
            return;
        };
        let status = match self.comp.destroy_surface(meta.badge, req.surface_id) {
            Ok(_) => {
                self.drop_backing(ws, req.surface_id);
                let _ = self.present_dirty();
                tprintln!(
                    "[display] surface #{} destroyed by badge=0x{:x}",
                    req.surface_id,
                    meta.badge
                );
                0
            }
            Err(code) => code,
        };
        let _ = ServiceServer::reply_pod(
            meta.reply_token,
            &SurfacePropsMsg::with_status(DISPLAY_OP_DESTROY_SURFACE, req.surface_id, status),
            &[],
        );
    }

    fn handle_peer_closed(&mut self, ws: &Waitset, key: u64) {
        let surf_id = (key - WS_KEY_LIVENESS_BASE) as u32;
        if self.comp.remove_by_id_unchecked(surf_id).is_some() {
            self.drop_backing(ws, surf_id);
            let blitted = self.present_dirty();
            tprintln!(
                "[display] client exited -> auto-reclaimed surface #{} (blitted={}px)",
                surf_id,
                blitted
            );
        }
    }

    fn drop_backing(&mut self, ws: &Waitset, surface_id: u32) {
        if let Some(idx) = self.find_backing_idx(surface_id) {
            let mut b = self.backings.swap_remove(idx);
            if let Some(lc) = b.live_ep_cap.take() {
                let _ = ws.del_endpoint(lc);
                let _ = cap_close(lc);
            }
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

struct StatusLineBuf {
    buf: [u8; 64],
    len: usize,
}

impl StatusLineBuf {
    fn new() -> Self {
        Self {
            buf: [0u8; 64],
            len: 0,
        }
    }

    fn as_bytes(&self) -> &[u8] {
        &self.buf[..self.len]
    }
}

impl core::fmt::Write for StatusLineBuf {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        let avail = self.buf.len().saturating_sub(self.len);
        let take = s.len().min(avail);
        self.buf[self.len..self.len + take].copy_from_slice(&s.as_bytes()[..take]);
        self.len += take;
        Ok(())
    }
}

fn display_main(ctx: &ServiceCtx) -> ! {
    tprintln!("[display] starting pid={} flags=0x{:x}", ctx.self_pid, ctx.flags);

    if (ctx.flags & BOOT_FLAG_FB_CAP) == 0 {
        tprintln!("[display] FATAL: missing BOOT_FLAG_FB_CAP");
        exit(1);
    }

    let hw = HwFramebuffer::open().unwrap_or_else(|e| {
        tprintln!("[display] FATAL: HwFramebuffer::open failed ({})", e);
        exit(2);
    });
    let w = hw.width();
    let h = hw.height();
    let bb = Backbuffer::new(w, h).unwrap_or_else(|| {
        tprintln!("[display] FATAL: Backbuffer::new({}x{}) OOM", w, h);
        exit(3);
    });
    let mut comp = Compositor::new(w, h);
    let mut status = StatusLineBuf::new();
    let _ = write!(
        &mut status,
        "Tamra OS 0.1  |  {}x{} {}bpp  |  Qet4 Compositor",
        w,
        h,
        hw.info().bytes_pp() * 8
    );
    comp.set_status_text(status.as_bytes());

    let mut state = DisplayServerState {
        hw,
        bb,
        comp,
        backings: Vec::new(),
        ops_count: 0,
        present_count: 0,
    };
    let initial_px = state.present_dirty();
    let initial_hash = state.bb.checksum_fnv1a();
    tprintln!(
        "[display] Framebuffer mapped ({}x{} pitch={}) | initial present={}px hash=0x{:016x}",
        w,
        h,
        state.hw.pitch(),
        initial_px,
        initial_hash
    );

    let reg = RegistryClient::from_ctx(ctx).unwrap_or_else(|e| {
        tprintln!("[display] FATAL: RegistryClient::from_ctx failed ({})", e);
        exit(4);
    });
    let mut server = ServiceServer::publish(&reg, b"display", ServiceKind::Display).unwrap_or_else(|e| {
        tprintln!("[display] FATAL: ServiceServer::publish('display') failed ({})", e);
        exit(5);
    });
    tprintln!("[display] service 'display' Ready & accepting clients...");
    let ws = *server.waitset();

    loop {
        let keep_running = match server.dispatch_once(0, |ev| match ev {
            ServerEvent::Request {
                op,
                payload,
                meta,
                ..
            } => state.handle_request(&ws, op, payload, &meta),
            ServerEvent::Inspect { meta } => state.handle_inspect(&meta),
            ServerEvent::Sleep { meta } => state.handle_sleep_wake(true, &meta),
            ServerEvent::Wake { meta } => state.handle_sleep_wake(false, &meta),
            ServerEvent::PeerClosed { key, .. } if key >= WS_KEY_LIVENESS_BASE => {
                state.handle_peer_closed(&ws, key);
            }
            ServerEvent::Shutdown => {
                tprintln!("[display] supervisor shutdown received");
            }
            _ => {}
        }) {
            Ok(cont) => cont,
            Err(e) => {
                tprintln!("[display] Waitset error ({})", e);
                exit(6);
            }
        };
        if !keep_running {
            break;
        }
    }

    exit(0)
}

service_entry!(display_main);
