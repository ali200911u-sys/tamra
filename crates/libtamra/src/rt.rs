// SPDX-License-Identifier: LicenseRef-Custom
// Copyright (c) 2026 Qtoom & Ameen. All rights reserved.

//! بيئة التشغيل القياسية (`crt0`, حالة العملية، مخصّص الكومة العالمي، ومعالج الذعر).

use core::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use tamra_proto::{BootHandshake, decode_pod};

use crate::boot::exit;
use crate::ipc::legacy_recv;
use crate::mem::TamraAllocator;
use crate::sync::SyncCell;

#[cfg_attr(target_os = "none", global_allocator)]
pub static GLOBAL_ALLOCATOR: TamraAllocator = TamraAllocator::new();

static SELF_PID: AtomicU64 = AtomicU64::new(0);
static REG_EP_CAP: AtomicU64 = AtomicU64::new(u64::MAX);
static HAS_HANDSHAKE: AtomicBool = AtomicBool::new(false);
static HANDSHAKE_CELL: SyncCell<BootHandshake> = SyncCell::new(BootHandshake::empty());

/// سياق التشغيل المُسلَّم من `init` إلى أي خدمة أو برنامج في تمرة.
#[derive(Clone, Copy)]
pub struct ServiceCtx {
    pub self_pid: u64,
    pub registry_ep_cap: u64,
    pub shm_cap: u64,
    pub service_kind: u16,
    pub flags: u64,
    pub arg0: u64,
}

#[inline(always)]
pub fn current_pid() -> u64 {
    SELF_PID.load(Ordering::Acquire)
}

#[inline(always)]
pub fn registry_ep_cap() -> Option<u64> {
    let v = REG_EP_CAP.load(Ordering::Acquire);
    if v == u64::MAX { None } else { Some(v) }
}

pub fn handshake() -> Option<BootHandshake> {
    if !HAS_HANDSHAKE.load(Ordering::Acquire) {
        return None;
    }
    // SAFETY: `HAS_HANDSHAKE` Release-Acquire confirms `HANDSHAKE_CELL` was written once before publication.
    Some(unsafe { *HANDSHAKE_CELL.get() })
}

/// تشغيل المهمة الجذرية (`init`, PID = 1) دون انتظار مصافحة صندوق بريد.
pub fn run_root(entry: fn() -> !) -> ! {
    SELF_PID.store(1, Ordering::Release);
    entry()
}

/// تشغيل خدمة/تطبيق مولود: يستقبل `BootHandshake` أولاً من `init` ثم يشغّل الدالة الرئيسية.
pub fn run_service(entry: fn(&ServiceCtx) -> !) -> ! {
    let mut raw = [0u8; core::mem::size_of::<BootHandshake>()];
    let Ok(n) = legacy_recv(&mut raw) else {
        exit(250);
    };
    let Some(hs) = decode_pod::<BootHandshake>(&raw[..n]) else {
        exit(251);
    };
    if !hs.is_valid() {
        exit(252);
    }

    // SAFETY: Single-threaded initialization prior to publishing `HAS_HANDSHAKE`.
    unsafe {
        *HANDSHAKE_CELL.get() = hs;
    }
    SELF_PID.store(hs.self_pid, Ordering::Release);
    REG_EP_CAP.store(hs.registry_ep_cap, Ordering::Release);
    HAS_HANDSHAKE.store(true, Ordering::Release);

    let ctx = ServiceCtx {
        self_pid: hs.self_pid,
        registry_ep_cap: hs.registry_ep_cap,
        shm_cap: hs.shm_cap,
        service_kind: hs.service_kind,
        flags: hs.flags,
        arg0: hs.arg0,
    };
    entry(&ctx)
}

#[cfg(target_os = "none")]
#[panic_handler]
fn tamra_panic(info: &core::panic::PanicInfo) -> ! {
    crate::io::log_fmt_unlocked(core::format_args!(
        "\n[tamra PANIC pid={}] {}\n",
        current_pid(),
        info
    ));
    exit(255)
}
