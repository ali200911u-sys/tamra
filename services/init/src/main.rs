// SPDX-License-Identifier: LicenseRef-Custom
// Copyright (c) 2026 Qtoom & Ameen. All rights reserved.

//! # init — مدير النظام والخدمات الجذري لنظام «تمرة» (PID 1)
//!
//! يربط محرك السياسات النقي [`init_core`] ببدائيات النواة (`libtamra` و`tamra_ipc`):
//! 1. إطلاق الخدمات من أرشيف `Q4RD` بمنح أقل الصلاحيات (`caps.rs`).
//! 2. تشغيل حافلة مسجّل الخدمات (`PING`, `REGISTER`, `READY`, `LOOKUP`, `LIST`, `STATUS`, `START/STOP/RESTART`).
//! 3. الإشراف الحي via `Waitset (EVT_PROC_EXIT)` لحصد الموتى وإعادة تشغيل الخدمات المتعطلة وفق سياساتها.

#![no_std]
#![no_main]

extern crate alloc;

mod caps;

use alloc::vec;
use alloc::vec::Vec;
use init_core::{LookupOutcome, SupervisorAction, SupervisorCore};
use libtamra::boot::{Q4rdArchive, boot_info, monotonic_ns, spawn_elf, waitpid, yield_now};
use libtamra::ipc::{Endpoint, cap_close, cap_mint, legacy_send};
use libtamra::mem::ShmRegion;
use libtamra::waitset::Waitset;
use libtamra::{root_entry, tprintln};
use qet4_abi::errno;
use qet4_abi::layout::PAGE_SIZE;
use qet4_abi::syscall::{
    CAP_READ, CAP_WRITE, EVT_PROC_EXIT, EVT_READABLE, MAX_IPC_DATA_BYTES, UserWaitEvent,
};
use tamra_ipc::codec::pack_pod;
use tamra_proto::{
    ActivationMode, BADGE_SUPERVISOR, BOOT_FLAG_ADMIN, BOOT_FLAG_FB_CAP, BOOT_FLAG_KBD_CAP,
    BOOT_FLAG_LOG_IO, BOOT_FLAG_MOUSE_CAP, BOOT_FLAG_PCI_CAPS, BOOT_FLAG_SHM_RO, BootHandshake,
    MAX_SERVICE_NAME, MsgHeader, REG_OP_GET_INITRD, REG_OP_LIST_COUNT, REG_OP_LIST_GET,
    REG_OP_LOOKUP, REG_OP_MANAGED_COUNT, REG_OP_MANAGED_GET, REG_OP_PING, REG_OP_READY,
    REG_OP_REGISTER, REG_OP_RESTART, REG_OP_START, REG_OP_STATUS, REG_OP_STOP, RegistryNameMsg,
    RegistryReplyMsg, RestartPolicy, SYS_OP_SHUTDOWN, ServiceKind, ServiceState, decode_pod,
    encode_pod,
};

const WS_KEY_REGISTRY: u64 = 1;
const WS_KEY_PROC_BASE: u64 = 0x1_0000;

struct BootProfile {
    name: &'static [u8],
    kind: ServiceKind,
    flags: u64,
    policy: RestartPolicy,
    mode: ActivationMode,
}

const BOOT_CATALOG: &[BootProfile] = &[
    BootProfile {
        name: b"dsd",
        kind: ServiceKind::Dispatch,
        flags: BOOT_FLAG_LOG_IO,
        policy: RestartPolicy::Always,
        mode: ActivationMode::Eager,
    },
    BootProfile {
        name: b"display",
        kind: ServiceKind::Display,
        flags: BOOT_FLAG_LOG_IO | BOOT_FLAG_FB_CAP,
        policy: RestartPolicy::Always,
        mode: ActivationMode::Eager,
    },
    BootProfile {
        name: b"input",
        kind: ServiceKind::Input,
        flags: BOOT_FLAG_LOG_IO | BOOT_FLAG_KBD_CAP | BOOT_FLAG_MOUSE_CAP,
        policy: RestartPolicy::Always,
        mode: ActivationMode::Eager,
    },
    BootProfile {
        name: b"vfs",
        kind: ServiceKind::Vfs,
        flags: BOOT_FLAG_LOG_IO | BOOT_FLAG_SHM_RO,
        policy: RestartPolicy::Always,
        mode: ActivationMode::Eager,
    },
    BootProfile {
        name: b"storage",
        kind: ServiceKind::Storage,
        flags: BOOT_FLAG_LOG_IO | BOOT_FLAG_PCI_CAPS,
        policy: RestartPolicy::Always,
        mode: ActivationMode::Eager,
    },
    BootProfile {
        name: b"net",
        kind: ServiceKind::Net,
        flags: BOOT_FLAG_LOG_IO | BOOT_FLAG_PCI_CAPS,
        policy: RestartPolicy::OnFailure,
        mode: ActivationMode::OnDemand,
    },
    BootProfile {
        name: b"updater",
        kind: ServiceKind::Updater,
        flags: BOOT_FLAG_LOG_IO | BOOT_FLAG_ADMIN,
        policy: RestartPolicy::OnFailure,
        mode: ActivationMode::OnDemand,
    },
    BootProfile {
        name: b"sysmgr",
        kind: ServiceKind::Power,
        flags: BOOT_FLAG_LOG_IO | BOOT_FLAG_ADMIN,
        policy: RestartPolicy::Always,
        mode: ActivationMode::Eager,
    },
    BootProfile {
        name: b"shell",
        kind: ServiceKind::App,
        flags: BOOT_FLAG_LOG_IO | BOOT_FLAG_ADMIN,
        policy: RestartPolicy::Always,
        mode: ActivationMode::Eager,
    },
    BootProfile {
        name: b"sys_probe",
        kind: ServiceKind::Probe,
        flags: BOOT_FLAG_LOG_IO,
        policy: RestartPolicy::OnFailure,
        mode: ActivationMode::Eager,
    },
];

struct InitSupervisor<'a> {
    core: SupervisorCore,
    archive: Q4rdArchive<'a>,
    registry_ep: Endpoint,
    waitset: Waitset,
    rx_buf: Vec<u8>,
    initrd_shm: Option<(ShmRegion, usize)>,
}

impl<'a> InitSupervisor<'a> {
    fn new(
        archive: Q4rdArchive<'a>,
        registry_ep: Endpoint,
        waitset: Waitset,
        initrd_shm: Option<(ShmRegion, usize)>,
    ) -> Self {
        Self {
            core: SupervisorCore::new(),
            archive,
            registry_ep,
            waitset,
            rx_buf: vec![0u8; MAX_IPC_DATA_BYTES],
            initrd_shm,
        }
    }

    fn execute_actions(&mut self, actions: Vec<SupervisorAction>) {
        for act in actions {
            match act {
                SupervisorAction::SpawnService {
                    spec_idx,
                    kind,
                    flags,
                    badge,
                    attempt,
                } => self.exec_spawn(spec_idx, kind, flags, badge, attempt),
                SupervisorAction::SendShutdown { ep_cap_slot, pid } => {
                    self.exec_send_shutdown(ep_cap_slot, pid);
                }
                SupervisorAction::CloseCap { cap_slot } => {
                    let _ = cap_close(cap_slot);
                }
            }
        }
    }

    fn exec_spawn(
        &mut self,
        spec_idx: usize,
        kind: ServiceKind,
        flags: u64,
        badge: u64,
        attempt: u32,
    ) {
        let mut name_buf = [0u8; MAX_SERVICE_NAME];
        let name_len = {
            let Some(n) = self.core.spec_name(spec_idx) else {
                self.core.mark_spawn_failed(spec_idx);
                return;
            };
            let len = n.len().min(MAX_SERVICE_NAME);
            name_buf[..len].copy_from_slice(&n[..len]);
            len
        };
        let name = &name_buf[..name_len];
        let name_str = core::str::from_utf8(name).unwrap_or("?");

        let Some(elf) = self.archive.find(name) else {
            tprintln!("[init] WARN: ELF missing for '{}'", name_str);
            self.core.mark_spawn_failed(spec_idx);
            return;
        };

        let (pid, legacy_port) = match spawn_elf(elf, None) {
            Ok(v) => v,
            Err(e) => {
                tprintln!("[init] WARN: spawn '{}' failed (err={})", name_str, e);
                self.core.mark_spawn_failed(spec_idx);
                return;
            }
        };

        let Ok(child_reg_cap) = self.registry_ep.mint_to(pid, CAP_WRITE, badge) else {
            tprintln!("[init] ERR: mint registry cap to pid={} failed", pid);
            self.core.mark_spawn_failed(spec_idx);
            return;
        };

        let granted_flags = caps::grant_service_caps(pid, flags);
        let _ = self.waitset.add_process(pid, WS_KEY_PROC_BASE + pid);

        let hs = BootHandshake {
            self_pid: pid,
            registry_ep_cap: child_reg_cap,
            shm_cap: u64::MAX,
            service_kind: kind as u16,
            flags: granted_flags,
            arg0: attempt as u64,
            ..BootHandshake::empty()
        };
        let mut hs_bytes = [0u8; core::mem::size_of::<BootHandshake>()];
        let Some(hs_len) = encode_pod(&hs, &mut hs_bytes) else {
            self.core.mark_spawn_failed(spec_idx);
            return;
        };
        if let Err(e) = legacy_send(legacy_port, &hs_bytes[..hs_len]) {
            tprintln!("[init] ERR: handshake to '{}' pid={} failed ({})", name_str, pid, e);
            self.core.mark_spawn_failed(spec_idx);
            return;
        }

        self.core.mark_spawned(spec_idx, pid);
        tprintln!(
            "[init] launched '{}' pid={} badge={} attempt={} flags=0x{:x}",
            name_str,
            pid,
            badge,
            attempt,
            granted_flags
        );
    }

    fn exec_send_shutdown(&self, ep_cap_slot: u64, pid: u64) {
        let Ok(sup_cap) = cap_mint(ep_cap_slot, 0, CAP_WRITE, BADGE_SUPERVISOR) else {
            tprintln!("[init] WARN: mint supervisor shutdown cap failed for pid={}", pid);
            return;
        };
        let ep = Endpoint::from_raw(sup_cap);
        let msg = MsgHeader::new(SYS_OP_SHUTDOWN, 0);
        let mut buf = [0u8; 32];
        if let Ok(n) = pack_pod(&msg, &mut buf) {
            let _ = ep.send(&buf[..n], &[]);
        }
    }

    fn drain_registry_requests(&mut self) {
        loop {
            let meta = match self.registry_ep.try_recv(&mut self.rx_buf) {
                Ok(m) => m,
                Err(code) if code == errno::EAGAIN || code == errno::ETIMEDOUT => break,
                Err(_) => break,
            };

            let payload = &self.rx_buf[..meta.data_len];
            let Some(hdr) = decode_pod::<MsgHeader>(payload) else {
                reply_err(meta.reply_token, 0, errno::EINVAL);
                continue;
            };
            if !hdr.is_valid() {
                reply_err(meta.reply_token, hdr.op, errno::EINVAL);
                continue;
            }

            let now = monotonic_ns();
            match hdr.op {
                REG_OP_PING => {
                    let rep = self.core.handle_ping(meta.badge, meta.sender_pid);
                    let _ = reply_pod(meta.reply_token, &rep, &[]);
                }
                REG_OP_REGISTER => {
                    let Some(req) = decode_pod::<RegistryNameMsg>(payload) else {
                        if let Some(c) = meta.cap(0) {
                            let _ = cap_close(c);
                        }
                        reply_err(meta.reply_token, REG_OP_REGISTER, errno::EINVAL);
                        continue;
                    };
                    let (rep, close_cap) = self.core.handle_register(
                        meta.badge,
                        meta.sender_pid,
                        &req,
                        meta.cap(0),
                    );
                    if let Some(c) = close_cap {
                        let _ = cap_close(c);
                    }
                    if rep.hdr.status == 0 {
                        let n = core::str::from_utf8(req.name_bytes()).unwrap_or("?");
                        tprintln!(
                            "[init] registered '{}' owner_pid={} badge={}",
                            n,
                            meta.sender_pid,
                            meta.badge
                        );
                    }
                    let _ = reply_pod(meta.reply_token, &rep, &[]);
                }
                REG_OP_READY => {
                    let Some(req) = decode_pod::<RegistryNameMsg>(payload) else {
                        reply_err(meta.reply_token, REG_OP_READY, errno::EINVAL);
                        continue;
                    };
                    let rep = self.core.handle_ready(meta.sender_pid, &req);
                    if rep.hdr.status == 0 {
                        let n = core::str::from_utf8(req.name_bytes()).unwrap_or("?");
                        tprintln!("[init] service '{}' Ready (pid={})", n, meta.sender_pid);
                    }
                    let _ = reply_pod(meta.reply_token, &rep, &[]);
                }
                REG_OP_LOOKUP => {
                    let Some(req) = decode_pod::<RegistryNameMsg>(payload) else {
                        reply_err(meta.reply_token, REG_OP_LOOKUP, errno::EINVAL);
                        continue;
                    };
                    match self.core.handle_lookup(meta.badge, &req, now) {
                        Ok(LookupOutcome::Found {
                            cap_slot: src_cap,
                            mint_badge,
                            rep,
                        }) => {
                            let Ok(dup_cap) = cap_mint(src_cap, 0, CAP_WRITE, mint_badge) else {
                                reply_err(meta.reply_token, REG_OP_LOOKUP, errno::EACCES);
                                continue;
                            };
                            if reply_pod(meta.reply_token, &rep, &[dup_cap]).is_err() {
                                let _ = cap_close(dup_cap);
                            }
                        }
                        Ok(LookupOutcome::Activate { actions, rep }) => {
                            let n = core::str::from_utf8(req.name_bytes()).unwrap_or("?");
                            tprintln!("[init] OnDemand trigger for '{}'", n);
                            let _ = reply_pod(meta.reply_token, &rep, &[]);
                            self.execute_actions(actions);
                        }
                        Err(rep) => {
                            let _ = reply_pod(meta.reply_token, &rep, &[]);
                        }
                    }
                }
                REG_OP_LIST_COUNT => {
                    let rep = self.core.handle_list_count();
                    let _ = reply_pod(meta.reply_token, &rep, &[]);
                }
                REG_OP_LIST_GET => {
                    let idx = decode_pod::<RegistryReplyMsg>(payload)
                        .map(|m| m.count_or_extra as usize)
                        .unwrap_or(usize::MAX);
                    let rep = self.core.handle_list_get(idx);
                    let _ = reply_pod(meta.reply_token, &rep, &[]);
                }
                REG_OP_MANAGED_COUNT => {
                    let rep = self.core.handle_managed_count();
                    let _ = reply_pod(meta.reply_token, &rep, &[]);
                }
                REG_OP_MANAGED_GET => {
                    let idx = decode_pod::<RegistryReplyMsg>(payload)
                        .map(|m| m.count_or_extra as usize)
                        .unwrap_or(usize::MAX);
                    let rep = self.core.handle_managed_get(idx, now);
                    let _ = reply_pod(meta.reply_token, &rep, &[]);
                }
                REG_OP_GET_INITRD => {
                    if !self.core.can_read_initrd_shm(meta.badge) {
                        reply_err(meta.reply_token, REG_OP_GET_INITRD, errno::EACCES);
                        continue;
                    }
                    let Some((ref shm, size)) = self.initrd_shm else {
                        reply_err(meta.reply_token, REG_OP_GET_INITRD, errno::ENOENT);
                        continue;
                    };
                    let Ok(ro_cap) = cap_mint(shm.cap_slot(), 0, CAP_READ, 0) else {
                        reply_err(meta.reply_token, REG_OP_GET_INITRD, errno::EACCES);
                        continue;
                    };
                    let mut rep = RegistryReplyMsg::empty(REG_OP_GET_INITRD, 0);
                    rep.count_or_extra = size as u64;
                    if reply_pod(meta.reply_token, &rep, &[ro_cap]).is_err() {
                        let _ = cap_close(ro_cap);
                    }
                }
                REG_OP_STATUS => {
                    let Some(req) = decode_pod::<RegistryNameMsg>(payload) else {
                        reply_err(meta.reply_token, REG_OP_STATUS, errno::EINVAL);
                        continue;
                    };
                    let rep = self.core.handle_status(&req, now);
                    let _ = reply_pod(meta.reply_token, &rep, &[]);
                }
                REG_OP_START | REG_OP_STOP | REG_OP_RESTART => {
                    let Some(req) = decode_pod::<RegistryNameMsg>(payload) else {
                        reply_err(meta.reply_token, hdr.op, errno::EINVAL);
                        continue;
                    };
                    match self.core.handle_control(meta.badge, hdr.op, &req, now) {
                        Ok((actions, rep)) => {
                            let _ = reply_pod(meta.reply_token, &rep, &[]);
                            self.execute_actions(actions);
                        }
                        Err(rep) => {
                            let _ = reply_pod(meta.reply_token, &rep, &[]);
                        }
                    }
                }
                _ => {
                    reply_err(meta.reply_token, hdr.op, errno::ENOSYS);
                }
            }
        }
    }

    fn handle_process_exit(&mut self, pid: u64) {
        let reaped = waitpid(pid);
        let _ = self.waitset.del_process(pid);
        let exit_code = reaped.as_ref().map(|(c, _)| *c).unwrap_or(u64::MAX);
        let exit_sig = reaped.as_ref().map(|(_, s)| *s).unwrap_or(0);
        let now = monotonic_ns();

        let (actions, outcome_opt) = self.core.on_process_exit(pid, exit_code, now);
        match outcome_opt {
            Some(out) => {
                let n = core::str::from_utf8(out.name_bytes()).unwrap_or("?");
                tprintln!(
                    "[init] exit & reaped '{}' (kind={}) pid={} code={} sig={} -> state={:?} next_attempt={}",
                    n,
                    out.kind as u16,
                    pid,
                    exit_code,
                    exit_sig,
                    out.new_state,
                    out.attempt
                );
                if out.new_state == ServiceState::Failed {
                    tprintln!("[init] ALERT: '{}' entered Failed state (crash-loop guard)", n);
                }
            }
            None => {
                tprintln!("[init] unmanaged process exit pid={} code={}", pid, exit_code);
            }
        }

        self.execute_actions(actions);
    }
}

fn reply_pod<T: Copy>(reply_token: u64, msg: &T, caps: &[u64]) -> libtamra::syscall::SysResult<()> {
    if reply_token == 0 {
        return Ok(());
    }
    let mut buf = [0u8; 256];
    let n = encode_pod(msg, &mut buf).ok_or(errno::EINVAL)?;
    Endpoint::reply(reply_token, &buf[..n], caps)
}

fn reply_err(reply_token: u64, op: u16, status: i64) {
    let _ = reply_pod(reply_token, &RegistryReplyMsg::empty(op, status), &[]);
}

fn register_boot_services(core: &mut SupervisorCore, archive: &Q4rdArchive<'_>) {
    for prof in BOOT_CATALOG {
        if archive.find(prof.name).is_some() {
            let _ = core.add_service_with_mode(
                prof.name,
                prof.kind,
                prof.flags,
                prof.policy,
                prof.mode,
            );
        }
    }
}

fn build_initrd_shm(archive: &Q4rdArchive<'_>) -> Option<(ShmRegion, usize)> {
    let raw = archive.as_bytes();
    if raw.is_empty() {
        return None;
    }
    let pages = (raw.len() + PAGE_SIZE as usize - 1) / PAGE_SIZE as usize;
    let mut shm = ShmRegion::create(pages).ok()?;
    let vaddr = shm.map_all(true).ok()?;
    // SAFETY: `shm` mapped `pages * PAGE_SIZE >= raw.len()` writable bytes at `vaddr`.
    unsafe {
        core::ptr::copy_nonoverlapping(raw.as_ptr(), vaddr as *mut u8, raw.len());
    }
    // Keep `shm` mapped in PID 1 so kernel `ShmObject::ref_count` stays >= 1 for `vfs` `/initrd`.
    Some((shm, raw.len()))
}

fn init_main() -> ! {
    tprintln!("");
    tprintln!("========================================");
    tprintln!(" Tamra OS Supervisor & Init (PID=1)");
    tprintln!("========================================");

    let bi = boot_info().unwrap_or_else(|e| {
        tprintln!("[init] FATAL: SYS_GET_BOOT_INFO failed ({})", e);
        libtamra::boot::exit(1)
    });
    tprintln!(
        "[init] ABI v{} | CPUs={} | RAM={}MB | fb={} | initrd={}B",
        bi.abi_version,
        bi.cpu_count,
        bi.total_ram_bytes / (1024 * 1024),
        bi.fb_present,
        bi.initrd_size
    );

    let archive =
        unsafe { Q4rdArchive::from_root_initrd(bi.initrd_size as usize) }.unwrap_or_else(|| {
            tprintln!("[init] FATAL: invalid Q4RD archive");
            libtamra::boot::exit(2)
        });
    let initrd_shm = build_initrd_shm(&archive);
    let registry_ep = Endpoint::create().unwrap_or_else(|e| {
        tprintln!("[init] FATAL: SYS_EP_CREATE failed ({})", e);
        libtamra::boot::exit(3)
    });
    let waitset = Waitset::create().unwrap_or_else(|e| {
        tprintln!("[init] FATAL: SYS_WAITSET_CREATE failed ({})", e);
        libtamra::boot::exit(4)
    });
    if let Err(e) = waitset.add_endpoint(registry_ep.cap_slot(), WS_KEY_REGISTRY) {
        tprintln!("[init] FATAL: waitset attach failed ({})", e);
        libtamra::boot::exit(5);
    }

    let mut sup = InitSupervisor::new(archive, registry_ep, waitset, initrd_shm);
    register_boot_services(&mut sup.core, &archive);
    tprintln!(
        "[init] Q4RD entries={} | managed_services={}",
        archive.count(),
        sup.core.count_managed()
    );

    let boot_actions = sup.core.prepare_boot_spawns(monotonic_ns());
    sup.execute_actions(boot_actions);

    tprintln!("[init] Supervisor event loop active (Waitset)...");
    let mut events = [UserWaitEvent::zeroed(); 16];
    loop {
        let n = match sup.waitset.wait(&mut events, 0) {
            Ok(c) => c,
            Err(code) if code == errno::ETIMEDOUT || code == errno::EINTR => continue,
            Err(e) => {
                tprintln!("[init] Waitset wait err={}", e);
                yield_now();
                continue;
            }
        };

        for ev in events[..n].iter() {
            if ev.key == WS_KEY_REGISTRY && (ev.events & EVT_READABLE) != 0 {
                sup.drain_registry_requests();
            } else if (ev.events & EVT_PROC_EXIT) != 0 && ev.key >= WS_KEY_PROC_BASE {
                sup.handle_process_exit(ev.key - WS_KEY_PROC_BASE);
            }
        }
    }
}

root_entry!(init_main);
