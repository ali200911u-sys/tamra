// SPDX-License-Identifier: LicenseRef-Custom
// Copyright (c) 2026 Qtoom & Ameen. All rights reserved.

//! غلاف أنفاق الذاكرة المشتركة المباشرة (`DirectLane`: `ShmRegion + SpscRing + Doorbell`).

use core::sync::atomic::AtomicU8;
use libtamra::ipc::{Endpoint, RecvMeta, cap_close};
use libtamra::mem::ShmRegion;
use qet4_abi::errno;
use qet4_abi::layout::PAGE_SIZE;
use tamra_proto::dsd::DsdLaneMsg;
use tamra_ring::{RING_HDR_SIZE, RingFrameHdr, SpscPage, SpscRing};

use crate::codec::IpcResult;

/// نفق مباشر بين عميل وخادم فوق `SHM` مع أجراس `EndpointObj`.
pub struct DirectLane {
    lane_id: u64,
    peer_badge: u64,
    shm: ShmRegion,
    base_vaddr: u64,
    total_pages: usize,
    pages_per_dir: usize,
    tx_page_off: u16,
    rx_page_off: u16,
    bell_rx: Endpoint,
    bell_tx: Endpoint,
}

impl DirectLane {
    /// بناء نفق مباشر من قدرات التسليم الثلاثة (`[shm_rw, bell_rx_ro, bell_tx_wo]`).
    pub fn from_handoff(msg: &DsdLaneMsg, meta: &RecvMeta) -> IpcResult<Self> {
        let Some(shm_cap) = meta.cap(0) else {
            return Err(errno::EBADF);
        };
        let Some(rx_cap) = meta.cap(1) else {
            let _ = cap_close(shm_cap);
            return Err(errno::EBADF);
        };
        let Some(tx_cap) = meta.cap(2) else {
            let _ = cap_close(shm_cap);
            let _ = cap_close(rx_cap);
            return Err(errno::EBADF);
        };

        let mut shm = ShmRegion::from_cap(shm_cap);
        let bell_rx = Endpoint::from_raw(rx_cap);
        let bell_tx = Endpoint::from_raw(tx_cap);

        let total_pages = msg.shm_pages as usize;
        let pages_per_dir = msg.pages_per_dir as usize;
        if total_pages == 0 || pages_per_dir == 0 {
            return Err(errno::EINVAL);
        }
        if msg.tx_page_off != u16::MAX
            && (msg.tx_page_off as usize).saturating_add(pages_per_dir) > total_pages
        {
            return Err(errno::ERANGE);
        }
        if msg.rx_page_off != u16::MAX
            && (msg.rx_page_off as usize).saturating_add(pages_per_dir) > total_pages
        {
            return Err(errno::ERANGE);
        }

        let base_vaddr = shm.map_all(true)?;
        Ok(Self {
            lane_id: msg.lane_id,
            peer_badge: msg.peer_badge,
            shm,
            base_vaddr,
            total_pages,
            pages_per_dir,
            tx_page_off: msg.tx_page_off,
            rx_page_off: msg.rx_page_off,
            bell_rx,
            bell_tx,
        })
    }

    pub const fn lane_id(&self) -> u64 {
        self.lane_id
    }

    pub const fn peer_badge(&self) -> u64 {
        self.peer_badge
    }

    pub const fn bell_rx_cap(&self) -> u64 {
        self.bell_rx.cap_slot()
    }

    pub fn has_tx(&self) -> bool {
        self.tx_page_off != u16::MAX
    }

    pub fn has_rx(&self) -> bool {
        self.rx_page_off != u16::MAX
    }

    fn ring_at_page(&self, page_off: u16) -> Option<SpscRing<'_>> {
        if page_off == u16::MAX {
            return None;
        }
        let off = page_off as usize;
        if off.saturating_add(self.pages_per_dir) > self.total_pages {
            return None;
        }
        let byte_start = self.base_vaddr as usize + off * PAGE_SIZE as usize;
        let data_bytes = self.pages_per_dir * PAGE_SIZE as usize - RING_HDR_SIZE;
        // SAFETY: `self.shm` mapped `total_pages` aligned writable pages at `self.base_vaddr`.
        let page = unsafe { &*(byte_start as *const SpscPage) };
        // SAFETY: `data_bytes` lies entirely inside the mapped `[byte_start + RING_HDR_SIZE..]` region.
        let data = unsafe {
            core::slice::from_raw_parts((byte_start + RING_HDR_SIZE) as *const AtomicU8, data_bytes)
        };
        SpscRing::from_parts(&page.prod, &page.cons, data).ok()
    }

    pub fn tx_ring(&self) -> Option<SpscRing<'_>> {
        self.ring_at_page(self.tx_page_off)
    }

    pub fn rx_ring(&self) -> Option<SpscRing<'_>> {
        self.ring_at_page(self.rx_page_off)
    }

    /// إرسال إطار عبر النفق المباشر وإطلاق جرس `Endpoint` تلقائياً فقط إذا كان الطرف الآخر نائماً.
    pub fn send_frame(&self, op: u16, flags: u32, payload: &[u8]) -> IpcResult<()> {
        let tx = self.tx_ring().ok_or(errno::ENOTSUP)?;
        let need_wake = tx.push_frame(op, flags, payload)?;
        if need_wake {
            match self.bell_tx.send(&[], &[]) {
                Ok(()) | Err(errno::EAGAIN) | Err(errno::ENOMEM) => {}
                Err(code) => return Err(code),
            }
        }
        Ok(())
    }

    /// سحب إطار واحد متاح من حلقة الاستقبال (`Ok(None)` إذا كانت فارغة).
    pub fn recv_frame(&self, out: &mut [u8]) -> IpcResult<Option<RingFrameHdr>> {
        let rx = self.rx_ring().ok_or(errno::ENOTSUP)?;
        rx.pop_frame(out)
    }

    /// استنزاف نبضات الجرس المتراكمة بعد الاستيقاظ من `Waitset`.
    pub fn drain_bell(&self) {
        let mut dummy = [0u8; 8];
        while self.bell_rx.try_recv(&mut dummy).is_ok() {}
    }

    /// انتظار وتلقّي الإطار التالي مع تسليح جرس `SeqCst` قبل النوم على `bell_rx`.
    pub fn wait_frame(&self, timeout_ns: u64, out: &mut [u8]) -> IpcResult<RingFrameHdr> {
        let rx = self.rx_ring().ok_or(errno::ENOTSUP)?;
        loop {
            if let Some(hdr) = rx.pop_frame(out)? {
                return Ok(hdr);
            }
            if rx.is_producer_closed() {
                return Err(errno::EPIPE);
            }
            if !rx.arm_bell_if_empty() {
                continue;
            }
            let res = self.bell_rx.recv(&mut [], timeout_ns);
            rx.disarm_bell();
            self.drain_bell();
            res?;
        }
    }
}

impl Drop for DirectLane {
    fn drop(&mut self) {
        if let Some(tx) = self.tx_ring() {
            tx.mark_producer_closed();
        }
        if let Some(rx) = self.rx_ring() {
            rx.mark_consumer_closed();
        }
        let _ = self.bell_tx.send(&[], &[]);
        let _ = self.shm.unmap();
    }
}
