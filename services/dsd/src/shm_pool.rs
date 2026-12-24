// SPDX-License-Identifier: LicenseRef-Custom
// Copyright (c) 2026 Qtoom & Ameen. All rights reserved.

//! غلاف تخصيص الذاكرة المشتركة (`ShmRegion`) وأجراس `EndpointObj` لأنفاق `DirectLane`.

use core::sync::atomic::AtomicU8;
use libtamra::ipc::{Endpoint, cap_close, cap_mint};
use libtamra::mem::ShmRegion;
use qet4_abi::errno;
use qet4_abi::layout::PAGE_SIZE;
use qet4_abi::syscall::{CAP_READ, CAP_WRITE};
use tamra_ring::{RING_HDR_SIZE, RING_MAGIC, SpscPage};

/// موارد النواة الفعلية لنفق واحد أثناء إنشائه واستخدامه.
pub struct LaneResources {
    pub lane_id: u64,
    pub shm: ShmRegion,
    pub pages_per_dir: usize,
    pub bidir: bool,
    pub bell_c2s: Option<Endpoint>,
    pub bell_s2c: Option<Endpoint>,
}

impl LaneResources {
    /// إنشاء كائن `SHM` مستقل، تهيئة رؤوس `SpscPage`، وإنشاء أجراس الاتجاهين.
    pub fn allocate(lane_id: u64, pages_per_dir: usize, bidir: bool) -> Result<Self, i64> {
        let total_pages = pages_per_dir * if bidir { 2 } else { 1 };
        let mut shm = ShmRegion::create(total_pages)?;
        let base = shm.map_all(true)?;

        init_ring_direction(base, pages_per_dir);
        if bidir {
            let rx_base = base + (pages_per_dir * PAGE_SIZE as usize) as u64;
            init_ring_direction(rx_base, pages_per_dir);
        }

        let bell_c2s = Endpoint::create()?;
        let bell_s2c = Endpoint::create()?;

        Ok(Self {
            lane_id,
            shm,
            pages_per_dir,
            bidir,
            bell_c2s: Some(bell_c2s),
            bell_s2c: Some(bell_s2c),
        })
    }

    /// تجهيز 3 قدرات للتسليم للخادم المستهدف (`[shm_rw, bell_c2s_ro, bell_s2c_wo]`) عبر `CAP_GRANT` المزال (moved).
    pub fn mint_for_server(&self) -> Result<[u64; 3], i64> {
        let shm_cap = cap_mint(self.shm.cap_slot(), 0, CAP_READ | CAP_WRITE, 0)?;
        let Ok(c2s) = self.bell_c2s.as_ref().ok_or(errno::EBADF)?.mint_self(CAP_READ, 0) else {
            let _ = cap_close(shm_cap);
            return Err(errno::ENOSPC);
        };
        let Ok(s2c) = self.bell_s2c.as_ref().ok_or(errno::EBADF)?.mint_self(CAP_WRITE, 0) else {
            let _ = cap_close(shm_cap);
            return Err(errno::ENOSPC);
        };
        Ok([shm_cap, c2s.into_raw(), s2c.into_raw()])
    }

    /// تجهيز 3 قدرات للتسليم للعميل الطالب (`[shm_rw, bell_s2c_ro, bell_c2s_wo]`) وإغلاق نسخ الأجراس لدى `dsd`.
    pub fn mint_for_client_and_release_bells(&mut self) -> Result<[u64; 3], i64> {
        let shm_cap = cap_mint(self.shm.cap_slot(), 0, CAP_READ | CAP_WRITE, 0)?;
        let Ok(s2c) = self.bell_s2c.as_ref().ok_or(errno::EBADF)?.mint_self(CAP_READ, 0) else {
            let _ = cap_close(shm_cap);
            return Err(errno::ENOSPC);
        };
        let Ok(c2s) = self.bell_c2s.as_ref().ok_or(errno::EBADF)?.mint_self(CAP_WRITE, 0) else {
            let _ = cap_close(shm_cap);
            return Err(errno::ENOSPC);
        };
        self.bell_c2s = None;
        self.bell_s2c = None;
        Ok([shm_cap, s2c.into_raw(), c2s.into_raw()])
    }

    /// إغلاق الأجراس إذا أُلغي النفق، ووسم الحلقات مغلقة قبل فك ربط الـ `ShmRegion`.
    pub fn mark_rings_closed(&self) {
        let Some(base) = self.shm.mapped_addr() else {
            return;
        };
        close_ring_direction(base);
        if self.bidir {
            let rx_base = base + (self.pages_per_dir * PAGE_SIZE as usize) as u64;
            close_ring_direction(rx_base);
        }
    }
}

fn init_ring_direction(base: u64, pages: usize) {
    let data_cap = (pages * PAGE_SIZE as usize).saturating_sub(RING_HDR_SIZE);
    // SAFETY: `base` points to `pages` freshly zero-allocated, 4KB-aligned writable SHM pages.
    let page = unsafe { &*(base as *const SpscPage) };
    page.init_zeroed(data_cap as u32);
}

fn close_ring_direction(base: u64) {
    // SAFETY: `base` remains mapped in `dsd` for the lifetime of `LaneResources`.
    let page = unsafe { &*(base as *const SpscPage) };
    if page.prod.magic.load(core::sync::atomic::Ordering::Acquire) == RING_MAGIC {
        let byte_len = PAGE_SIZE as usize - RING_HDR_SIZE;
        // SAFETY: `data` slice covers `byte_len` atomic bytes inside `SpscPage`.
        let data_slice = unsafe {
            core::slice::from_raw_parts((base as usize + RING_HDR_SIZE) as *const AtomicU8, byte_len)
        };
        if let Ok(ring) = tamra_ring::SpscRing::from_parts(&page.prod, &page.cons, data_slice) {
            ring.mark_producer_closed();
            ring.mark_consumer_closed();
        }
    }
}
