// SPDX-License-Identifier: LicenseRef-Custom
// Copyright (c) 2026 Qtoom & Ameen. All rights reserved.

//! # input — خادم الإدخال (لوحة المفاتيح والفأرة `PS/2`) لنظام «تمرة»
//!
//! صلاحياته العتادية الحصرية: `CapType::Io(0x60)` (`0x60`/`0x64`) + `CapType::Irq(1)` + `CapType::Irq(12)`.
//! يربط الحزمتين النقيتين [`input_ps2`] و[`input_keymap`] بحلقة `Waitset (WAIT_KIND_IRQ)`.

#![no_std]
#![no_main]

extern crate alloc;

mod hw_ps2;

use alloc::collections::VecDeque;
use alloc::vec::Vec;
use hw_ps2::HwPs2;
use input_keymap::ScancodeDecoder;
use input_ps2::{MouseDecoder, Ps2Byte, flush_output, init_i8042, poll_next_byte};
use libtamra::boot::{exit, monotonic_ns};
use libtamra::dev::irq_ack;
use libtamra::ipc::{Endpoint, cap_close};
use libtamra::rt::ServiceCtx;
use libtamra::waitset::Waitset;
use libtamra::{service_entry, tprintln};
use qet4_abi::errno;
use tamra_ipc::codec::pack_pod;
use tamra_ipc::{DsdClient, RegistryClient, ServerEvent, ServiceClient, ServiceServer};
use tamra_proto::display::{
    DISPLAY_OP_SET_CURSOR, DisplayInfoMsg, SURFACE_FLAG_VISIBLE, SurfacePropsMsg,
};
use tamra_proto::dsd::DSD_FLAG_RETAINED;
use tamra_proto::input::{
    INPUT_OP_POLL_EVENT, INPUT_OP_SET_POINTER_BOUNDS, INPUT_OP_SUBSCRIBE, InputEventMsg,
    PointerBoundsMsg,
};
use tamra_proto::{
    BOOT_FLAG_KBD_CAP, BOOT_FLAG_MOUSE_CAP, SYS_OP_SLEEP, SYS_OP_WAKE, ServiceKind,
    ServiceTelemetryMsg, TELEMETRY_FLAG_AWAKE, TELEMETRY_FLAG_SLEEPING, decode_pod,
};

const IRQ_KBD: u64 = 1;
const IRQ_MOUSE: u64 = 12;
const WS_KEY_IRQ_KBD: u64 = 0x101;
const WS_KEY_IRQ_MOUSE: u64 = 0x10C;
const WS_KEY_SUB_BASE: u64 = 0x1000;
const MAX_SUBSCRIBERS: usize = 16;
const MAX_EVENT_QUEUE: usize = 64;
const MAX_DRAIN_BYTES: usize = 64;

struct Subscriber {
    id: u32,
    ep: Endpoint,
    live_cap: Option<u64>,
}

struct InputServerState {
    hw: HwPs2,
    kbd: ScancodeDecoder,
    mouse: MouseDecoder,
    display: Option<ServiceClient>,
    dsd: Option<DsdClient>,
    bounds_w: u32,
    bounds_h: u32,
    cursor_x: i32,
    cursor_y: i32,
    buttons: u8,
    sleeping: bool,
    key_events: u64,
    mouse_events: u64,
    last_activity_ns: u64,
    next_sub_id: u32,
    subs: Vec<Subscriber>,
    queue: VecDeque<InputEventMsg>,
}

impl InputServerState {
    fn drain_ps2(&mut self, ws: &Waitset) {
        let mut cursor_dirty = false;
        for _ in 0..MAX_DRAIN_BYTES {
            let Some(byte) = poll_next_byte(&mut self.hw) else {
                break;
            };
            match byte {
                Ps2Byte::Keyboard(sc) => {
                    if let Some(ev) = self.kbd.feed(sc) {
                        self.key_events += 1;
                        self.last_activity_ns = monotonic_ns();
                        if ev.pressed && (self.key_events <= 12 || ev.ch != 0) {
                            let label = if ev.ch >= 0x20 && ev.ch <= 0x7E {
                                ev.ch as char
                            } else {
                                '.'
                            };
                            tprintln!(
                                "[input] key down code=0x{:x} ch='{}' mod=0x{:x}",
                                ev.keycode,
                                label,
                                ev.modifiers
                            );
                        }
                        let msg = InputEventMsg::key(
                            ev.pressed,
                            ev.keycode,
                            ev.ch,
                            ev.modifiers,
                            ev.extended,
                        );
                        self.enqueue_and_broadcast(ws, msg);
                    }
                }
                Ps2Byte::Mouse(b) => {
                    if let Some(pkt) = self.mouse.feed(b) {
                        self.mouse_events += 1;
                        self.last_activity_ns = monotonic_ns();
                        let max_x = self.bounds_w.saturating_sub(1) as i32;
                        let max_y = self.bounds_h.saturating_sub(1) as i32;
                        let nx = (self.cursor_x + pkt.dx as i32).clamp(0, max_x);
                        let ny = (self.cursor_y - pkt.dy as i32).clamp(0, max_y);
                        let moved = nx != self.cursor_x || ny != self.cursor_y;
                        let btn_changed = pkt.buttons != self.buttons;
                        self.cursor_x = nx;
                        self.cursor_y = ny;
                        self.buttons = pkt.buttons;

                        if moved {
                            cursor_dirty = true;
                            let msg = InputEventMsg::mouse_move(nx, ny, pkt.buttons);
                            self.enqueue_and_broadcast(ws, msg);
                        }
                        if btn_changed {
                            tprintln!(
                                "[input] mouse btn=0x{:x} @ ({},{})",
                                pkt.buttons,
                                nx,
                                ny
                            );
                            let msg = InputEventMsg::mouse_button(nx, ny, pkt.buttons);
                            self.enqueue_and_broadcast(ws, msg);
                        } else if moved && (self.mouse_events <= 8 || self.mouse_events % 8 == 0) {
                            tprintln!("[input] mouse move ({},{}) n={}", nx, ny, self.mouse_events);
                        }
                    }
                }
            }
        }

        if cursor_dirty && !self.sleeping {
            self.push_cursor_to_display();
        }
    }

    fn push_cursor_to_display(&mut self) {
        let Some(ref disp) = self.display else {
            return;
        };
        let req = SurfacePropsMsg::new(
            DISPLAY_OP_SET_CURSOR,
            0,
            self.cursor_x,
            self.cursor_y,
            0,
            0,
            SURFACE_FLAG_VISIBLE,
        );
        if let Err(code) = disp.send_pod(&req, &[]) {
            if code == errno::EPIPE {
                self.display = None;
            }
        }
    }

    fn enqueue_and_broadcast(&mut self, ws: &Waitset, msg: InputEventMsg) {
        if self.queue.len() >= MAX_EVENT_QUEUE {
            let _ = self.queue.pop_front();
        }
        self.queue.push_back(msg);

        let mut tx = [0u8; 64];
        let Ok(n) = pack_pod(&msg, &mut tx) else {
            return;
        };
        if let Some(ref dsd) = self.dsd {
            let _ = dsd.publish(b"input.event", &tx[..n], 0);
        }
        let mut i = 0;
        while i < self.subs.len() {
            if let Err(code) = self.subs[i].ep.send(&tx[..n], &[]) {
                if code == errno::EPIPE {
                    let sub = self.subs.swap_remove(i);
                    if let Some(lc) = sub.live_cap {
                        let _ = ws.del_endpoint(lc);
                        let _ = cap_close(lc);
                    }
                    continue;
                }
            }
            i += 1;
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
            INPUT_OP_SUBSCRIBE => {
                let Some(sub_ep_cap) = meta.cap(0) else {
                    close_unused_caps(meta, 0);
                    let _ = ServiceServer::reply_status(meta.reply_token, op, errno::EBADF);
                    return;
                };
                let live_opt = meta.cap(1);
                close_unused_caps(meta, 2);

                if self.subs.len() >= MAX_SUBSCRIBERS {
                    let _ = cap_close(sub_ep_cap);
                    if let Some(lc) = live_opt {
                        let _ = cap_close(lc);
                    }
                    let _ = ServiceServer::reply_status(meta.reply_token, op, errno::ENOSPC);
                    return;
                }

                let id = self.next_sub_id;
                self.next_sub_id = self.next_sub_id.wrapping_add(1).max(1);
                let live_attached = if let Some(lc) = live_opt {
                    if ws.add_endpoint(lc, WS_KEY_SUB_BASE + id as u64).is_ok() {
                        Some(lc)
                    } else {
                        let _ = cap_close(lc);
                        None
                    }
                } else {
                    None
                };

                self.subs.push(Subscriber {
                    id,
                    ep: Endpoint::from_raw(sub_ep_cap),
                    live_cap: live_attached,
                });
                let _ = ServiceServer::reply_status(meta.reply_token, op, 0);
            }
            INPUT_OP_POLL_EVENT => {
                close_unused_caps(meta, 0);
                let rep = self
                    .queue
                    .pop_front()
                    .unwrap_or_else(|| InputEventMsg::empty(INPUT_OP_POLL_EVENT, 0));
                let _ = ServiceServer::reply_pod(meta.reply_token, &rep, &[]);
            }
            INPUT_OP_SET_POINTER_BOUNDS => {
                close_unused_caps(meta, 0);
                let Some(req) = decode_pod::<PointerBoundsMsg>(payload) else {
                    let _ = ServiceServer::reply_status(meta.reply_token, op, errno::EINVAL);
                    return;
                };
                if req.width == 0 || req.height == 0 {
                    let _ = ServiceServer::reply_status(meta.reply_token, op, errno::EINVAL);
                    return;
                }
                self.bounds_w = req.width;
                self.bounds_h = req.height;
                self.cursor_x = self.cursor_x.clamp(0, req.width.saturating_sub(1) as i32);
                self.cursor_y = self.cursor_y.clamp(0, req.height.saturating_sub(1) as i32);
                let _ = ServiceServer::reply_status(meta.reply_token, op, 0);
            }
            _ => {
                close_unused_caps(meta, 0);
                let _ = ServiceServer::reply_status(meta.reply_token, op, errno::ENOSYS);
            }
        }
    }

    fn handle_peer_closed(&mut self, ws: &Waitset, key: u64) {
        let sub_id = (key - WS_KEY_SUB_BASE) as u32;
        if let Some(idx) = self.subs.iter().position(|s| s.id == sub_id) {
            let sub = self.subs.swap_remove(idx);
            if let Some(lc) = sub.live_cap {
                let _ = ws.del_endpoint(lc);
                let _ = cap_close(lc);
            }
        }
    }

    fn handle_inspect(&self, meta: &tamra_ipc::RecvMeta) {
        let mut tel = ServiceTelemetryMsg::empty(ServiceKind::Input as u16, 0);
        tel.power_flags = if self.sleeping {
            TELEMETRY_FLAG_SLEEPING
        } else {
            TELEMETRY_FLAG_AWAKE
        };
        tel.active_objects = self.subs.len() as u32;
        tel.metric_aux = ((self.cursor_x.max(0) as u32) << 16) | (self.cursor_y.max(0) as u32 & 0xFFFF);
        tel.ops_count = self.key_events;
        tel.secondary_count = self.mouse_events;
        let _ = ServiceServer::reply_pod(meta.reply_token, &tel, &[]);
    }

    fn handle_sleep_wake(&mut self, sleeping: bool, meta: &tamra_ipc::RecvMeta) {
        self.sleeping = sleeping;
        let op = if sleeping { SYS_OP_SLEEP } else { SYS_OP_WAKE };
        tprintln!(
            "[input] power transition -> {} (last_activity_ns={})",
            if sleeping { "SLEEP" } else { "WAKE" },
            self.last_activity_ns
        );
        let _ = ServiceServer::reply_status(meta.reply_token, op, 0);
    }
}

fn close_unused_caps(meta: &tamra_ipc::RecvMeta, keep_from: usize) {
    for i in keep_from..meta.cap_count {
        if let Some(c) = meta.cap(i) {
            let _ = cap_close(c);
        }
    }
}

fn connect_display(reg: &RegistryClient) -> (Option<ServiceClient>, u32, u32) {
    let Ok(disp) = reg.wait_connect(b"display", 3000) else {
        return (None, 1024, 768);
    };
    let req = DisplayInfoMsg::empty(0);
    if let Ok((info, _)) = disp.call_pod::<DisplayInfoMsg, DisplayInfoMsg>(&req, &[]) {
        if info.width > 0 && info.height > 0 {
            return (Some(disp), info.width, info.height);
        }
    }
    (Some(disp), 1024, 768)
}

fn input_main(ctx: &ServiceCtx) -> ! {
    tprintln!("[input] starting pid={} flags=0x{:x}", ctx.self_pid, ctx.flags);
    if (ctx.flags & BOOT_FLAG_KBD_CAP) == 0 {
        tprintln!("[input] FATAL: missing BOOT_FLAG_KBD_CAP");
        exit(1);
    }
    let has_mouse = (ctx.flags & BOOT_FLAG_MOUSE_CAP) != 0;

    let mut hw = HwPs2::new();
    let report = init_i8042(&mut hw, has_mouse);
    tprintln!(
        "[input] i8042 init: flushed={} kbd={} mouse={}",
        report.flushed,
        report.kbd_enabled,
        report.mouse_enabled
    );

    let reg = RegistryClient::from_ctx(ctx).unwrap_or_else(|e| {
        tprintln!("[input] FATAL: RegistryClient::from_ctx failed ({})", e);
        exit(2);
    });
    let (display, bw, bh) = connect_display(&reg);
    let init_x = (bw / 2 + 120).min(bw.saturating_sub(1)) as i32;
    let init_y = (bh / 2 + 64).min(bh.saturating_sub(1)) as i32;

    let dsd = match DsdClient::connect(&reg, ServiceKind::Input) {
        Ok(client) => {
            let _ = client.register_node(ServiceKind::Input, b"input", b"tamra.input.v1", 0);
            let _ = client.publish(b"input.status", b"kbd+mouse ready", DSD_FLAG_RETAINED);
            Some(client)
        }
        Err(e) => {
            tprintln!("[input] WARN: DsdClient connect failed ({})", e);
            None
        }
    };

    let mut server = ServiceServer::publish(&reg, b"input", ServiceKind::Input).unwrap_or_else(|e| {
        tprintln!("[input] FATAL: ServiceServer::publish('input') failed ({})", e);
        exit(3);
    });
    let ws = *server.waitset();

    // ربط مقاطعتَي لوحة المفاتيح والفأرة مباشرةً بمجمّع Waitset (`WAIT_KIND_IRQ`)
    if let Err(e) = server.add_irq(IRQ_KBD, WS_KEY_IRQ_KBD) {
        tprintln!("[input] FATAL: add_irq(1) failed ({})", e);
        exit(4);
    }
    if has_mouse {
        if let Err(e) = server.add_irq(IRQ_MOUSE, WS_KEY_IRQ_MOUSE) {
            tprintln!("[input] WARN: add_irq(12) failed ({})", e);
        }
    }
    let _ = flush_output(&mut hw, 64);
    let _ = irq_ack(IRQ_KBD);
    if has_mouse {
        let _ = irq_ack(IRQ_MOUSE);
    }

    tprintln!(
        "[input] service 'input' Ready (bounds={}x{}, display_linked={}, dsd={})",
        bw,
        bh,
        display.is_some(),
        dsd.is_some()
    );

    let mut state = InputServerState {
        hw,
        kbd: ScancodeDecoder::new(),
        mouse: MouseDecoder::new(),
        display,
        dsd,
        bounds_w: bw,
        bounds_h: bh,
        cursor_x: init_x,
        cursor_y: init_y,
        buttons: 0,
        sleeping: false,
        key_events: 0,
        mouse_events: 0,
        last_activity_ns: monotonic_ns(),
        next_sub_id: 1,
        subs: Vec::new(),
        queue: VecDeque::new(),
    };

    loop {
        let keep_running = match server.dispatch_once(0, |ev| match ev {
            ServerEvent::Irq { key, vector }
                if key == WS_KEY_IRQ_KBD || key == WS_KEY_IRQ_MOUSE =>
            {
                state.drain_ps2(&ws);
                let _ = irq_ack(vector as u64);
                state.drain_ps2(&ws);
            }
            ServerEvent::Request {
                op,
                payload,
                meta,
                ..
            } => state.handle_request(&ws, op, payload, &meta),
            ServerEvent::Inspect { meta } => state.handle_inspect(&meta),
            ServerEvent::Sleep { meta } => state.handle_sleep_wake(true, &meta),
            ServerEvent::Wake { meta } => state.handle_sleep_wake(false, &meta),
            ServerEvent::PeerClosed { key, .. } if key >= WS_KEY_SUB_BASE => {
                state.handle_peer_closed(&ws, key);
            }
            ServerEvent::Shutdown => {
                tprintln!("[input] supervisor shutdown received");
            }
            _ => {}
        }) {
            Ok(cont) => cont,
            Err(e) => {
                tprintln!("[input] Waitset error ({})", e);
                exit(5);
            }
        };
        if !keep_running {
            break;
        }
    }

    exit(0)
}

service_entry!(input_main);
