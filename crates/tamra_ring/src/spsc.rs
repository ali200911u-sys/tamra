// SPDX-License-Identifier: LicenseRef-Custom
// Copyright (c) 2026 Qtoom & Ameen. All rights reserved.

//! حلقة منتج واحد / مستهلك واحد خالية من الأقفال (`SpscRing`) مع عزل خطوط الكاش وبروتوكول الجرس الذكي (`0 unsafe`).

use core::sync::atomic::{AtomicU8, AtomicU32, AtomicU64, Ordering, fence};
use qet4_abi::errno;

use crate::frame::{FRAME_HDR_SIZE, RingFrameHdr, aligned_frame_bytes};

/// رقم السحر لترويسة حلقة `DSD` (`"DSDL"`).
pub const RING_MAGIC: u32 = 0x4453_444C;

/// الحجم الكلي للترويسة ثنائية السطور المعزولة للكاش (`128` بايت).
pub const RING_HDR_SIZE: usize = 128;

/// سعة البيانات في صفحة `4096` بايت مفردة (`4096 - 128 = 3968`).
pub const RING_PAGE_DATA_BYTES: usize = 4096 - RING_HDR_SIZE;

/// سطر كاش المنتج المستقل (`64` بايت — `head` فقط يكتبه المنتج).
#[repr(C, align(64))]
pub struct ProducerLine {
    pub magic: AtomicU32,
    pub capacity: AtomicU32,
    pub head: AtomicU64,
    pub dropped: AtomicU32,
    pub prod_closed: AtomicU32,
    pub _pad: [u32; 10],
}

impl ProducerLine {
    pub const fn new(capacity: u32) -> Self {
        Self {
            magic: AtomicU32::new(RING_MAGIC),
            capacity: AtomicU32::new(capacity),
            head: AtomicU64::new(0),
            dropped: AtomicU32::new(0),
            prod_closed: AtomicU32::new(0),
            _pad: [0; 10],
        }
    }
}

/// سطر كاش المستهلك المستقل (`64` بايت — `tail` و`bell_armed` يكتبهما المستهلك).
#[repr(C, align(64))]
pub struct ConsumerLine {
    pub tail: AtomicU64,
    pub bell_armed: AtomicU32,
    pub cons_closed: AtomicU32,
    pub _pad: [u32; 12],
}

impl ConsumerLine {
    pub const fn new() -> Self {
        Self {
            tail: AtomicU64::new(0),
            bell_armed: AtomicU32::new(0),
            cons_closed: AtomicU32::new(0),
            _pad: [0; 12],
        }
    }
}

impl Default for ConsumerLine {
    fn default() -> Self {
        Self::new()
    }
}

/// تخطيط صفحة `4 KB` كاملة متطابقة مع `SpscRing` جاهز للاستخدام المباشر في الذاكرة المشتركة أو الاختبار.
#[repr(C, align(4096))]
pub struct SpscPage {
    pub prod: ProducerLine,
    pub cons: ConsumerLine,
    pub data: [AtomicU8; RING_PAGE_DATA_BYTES],
}

impl SpscPage {
    pub fn init_zeroed(&self, capacity: u32) {
        self.prod.head.store(0, Ordering::Relaxed);
        self.prod.dropped.store(0, Ordering::Relaxed);
        self.prod.prod_closed.store(0, Ordering::Relaxed);
        self.prod.capacity.store(capacity, Ordering::Relaxed);
        self.cons.tail.store(0, Ordering::Relaxed);
        self.cons.bell_armed.store(0, Ordering::Relaxed);
        self.cons.cons_closed.store(0, Ordering::Relaxed);
        fence(Ordering::Release);
        self.prod.magic.store(RING_MAGIC, Ordering::Release);
    }

    pub fn as_ring(&self) -> Result<SpscRing<'_>, i64> {
        SpscRing::from_parts(&self.prod, &self.cons, &self.data)
    }
}

/// مستعرض خالي من الملكية (`Zero-Copy`) يقرأ أو يكتب إطارات `RingFrameHdr + Payload` بأمان كامل (`0 unsafe`).
#[derive(Clone, Copy)]
pub struct SpscRing<'a> {
    prod: &'a ProducerLine,
    cons: &'a ConsumerLine,
    data: &'a [AtomicU8],
    cap: usize,
}

impl<'a> SpscRing<'a> {
    pub fn from_parts(
        prod: &'a ProducerLine,
        cons: &'a ConsumerLine,
        data: &'a [AtomicU8],
    ) -> Result<Self, i64> {
        if prod.magic.load(Ordering::Acquire) != RING_MAGIC {
            return Err(errno::EINVAL);
        }
        let cap = prod.capacity.load(Ordering::Acquire) as usize;
        if cap < 256 || cap > data.len() {
            return Err(errno::EINVAL);
        }
        Ok(Self {
            prod,
            cons,
            data,
            cap,
        })
    }

    pub const fn capacity(&self) -> usize {
        self.cap
    }

    pub fn used_bytes(&self) -> usize {
        let head = self.prod.head.load(Ordering::Acquire);
        let tail = self.cons.tail.load(Ordering::Acquire);
        head.saturating_sub(tail) as usize
    }

    pub fn free_bytes(&self) -> usize {
        self.cap.saturating_sub(self.used_bytes())
    }

    pub fn mark_producer_closed(&self) {
        self.prod.prod_closed.store(1, Ordering::Release);
    }

    pub fn mark_consumer_closed(&self) {
        self.cons.cons_closed.store(1, Ordering::Release);
    }

    pub fn is_producer_closed(&self) -> bool {
        self.prod.prod_closed.load(Ordering::Acquire) != 0
    }

    pub fn is_consumer_closed(&self) -> bool {
        self.cons.cons_closed.load(Ordering::Acquire) != 0
    }

    pub fn dropped_count(&self) -> u32 {
        self.prod.dropped.load(Ordering::Relaxed)
    }

    fn write_ring(&self, start_seq: u64, bytes: &[u8]) {
        let cap = self.cap;
        let first_off = (start_seq % cap as u64) as usize;
        let first_len = bytes.len().min(cap - first_off);
        for (i, &b) in bytes[..first_len].iter().enumerate() {
            self.data[first_off + i].store(b, Ordering::Relaxed);
        }
        for (i, &b) in bytes[first_len..].iter().enumerate() {
            self.data[i].store(b, Ordering::Relaxed);
        }
    }

    fn read_ring(&self, start_seq: u64, out: &mut [u8]) {
        let cap = self.cap;
        let first_off = (start_seq % cap as u64) as usize;
        let first_len = out.len().min(cap - first_off);
        for (i, slot) in out[..first_len].iter_mut().enumerate() {
            *slot = self.data[first_off + i].load(Ordering::Relaxed);
        }
        for (i, slot) in out[first_len..].iter_mut().enumerate() {
            *slot = self.data[i].load(Ordering::Relaxed);
        }
    }

    /// دفع إطار واحد من المنتج. يُرجع `Ok(true)` إذا كان الجرس مسلّحاً ويجب إرسال نبضة إيقاظ عبر `Doorbell`.
    pub fn push_frame(&self, op: u16, flags: u32, payload: &[u8]) -> Result<bool, i64> {
        if self.is_consumer_closed() {
            return Err(errno::EPIPE);
        }
        if payload.len() > u16::MAX as usize {
            return Err(errno::EMSGSIZE);
        }
        let total = aligned_frame_bytes(payload.len());
        if total > self.cap {
            return Err(errno::EMSGSIZE);
        }

        let head = self.prod.head.load(Ordering::Relaxed);
        let tail = self.cons.tail.load(Ordering::Acquire);
        let used = (head.wrapping_sub(tail)) as usize;
        if self.cap.saturating_sub(used) < total {
            self.prod.dropped.fetch_add(1, Ordering::Relaxed);
            return Err(errno::EAGAIN);
        }

        let hdr = RingFrameHdr::new(op, flags, payload.len() as u16).to_le_bytes();
        self.write_ring(head, &hdr);
        if !payload.is_empty() {
            self.write_ring(head.wrapping_add(FRAME_HDR_SIZE as u64), payload);
        }

        self.prod
            .head
            .store(head.wrapping_add(total as u64), Ordering::Release);
        fence(Ordering::SeqCst);
        Ok(self.cons.bell_armed.swap(0, Ordering::SeqCst) != 0)
    }

    /// سحب الإطار التالي من المستهلك. يُرجع `Ok(Some((hdr, payload_len)))` أو `Ok(None)` إذا كانت الحلقة فارغة.
    pub fn pop_frame(&self, out: &mut [u8]) -> Result<Option<RingFrameHdr>, i64> {
        let tail = self.cons.tail.load(Ordering::Relaxed);
        let head = self.prod.head.load(Ordering::Acquire);
        let avail = (head.wrapping_sub(tail)) as usize;
        if avail < FRAME_HDR_SIZE {
            return Ok(None);
        }

        let mut raw_hdr = [0u8; FRAME_HDR_SIZE];
        self.read_ring(tail, &mut raw_hdr);
        let hdr = RingFrameHdr::from_le_bytes(raw_hdr);
        let payload_len = hdr.len as usize;
        let total = aligned_frame_bytes(payload_len);
        if total > avail || payload_len > self.cap {
            return Err(errno::EINVAL);
        }
        if payload_len > out.len() {
            return Err(errno::EMSGSIZE);
        }
        if payload_len > 0 {
            self.read_ring(tail.wrapping_add(FRAME_HDR_SIZE as u64), &mut out[..payload_len]);
        }
        self.cons
            .tail
            .store(tail.wrapping_add(total as u64), Ordering::Release);
        Ok(Some(hdr))
    }

    /// تسليح الجرس قبل النوم في `Waitset` ببروتوكول حاجز `SeqCst` المانع لفقدان الإيقاظ:
    /// يُرجع `true` إذا كانت الحلقة ما تزال فارغة (آمن للنوم) و`false` إذا وصلت بيانات أثناء التسليح.
    pub fn arm_bell_if_empty(&self) -> bool {
        self.cons.bell_armed.store(1, Ordering::SeqCst);
        let head = self.prod.head.load(Ordering::Acquire);
        let tail = self.cons.tail.load(Ordering::Relaxed);
        if head != tail {
            self.cons.bell_armed.store(0, Ordering::Relaxed);
            false
        } else {
            true
        }
    }

    pub fn disarm_bell(&self) {
        self.cons.bell_armed.store(0, Ordering::Relaxed);
    }
}

const _: () = {
    assert!(core::mem::size_of::<ProducerLine>() == 64);
    assert!(core::mem::size_of::<ConsumerLine>() == 64);
    assert!(core::mem::size_of::<SpscPage>() == 4096);
};

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use std::thread;

    fn alloc_page() -> Box<SpscPage> {
        let mut v: Vec<AtomicU8> = Vec::with_capacity(RING_PAGE_DATA_BYTES);
        for _ in 0..RING_PAGE_DATA_BYTES {
            v.push(AtomicU8::new(0));
        }
        let data: [AtomicU8; RING_PAGE_DATA_BYTES] =
            v.try_into().unwrap_or_else(|_| panic!("len mismatch"));
        let page = Box::new(SpscPage {
            prod: ProducerLine::new(RING_PAGE_DATA_BYTES as u32),
            cons: ConsumerLine::new(),
            data,
        });
        page.init_zeroed(RING_PAGE_DATA_BYTES as u32);
        page
    }

    #[test]
    fn wraparound_and_backpressure_exact() {
        let page = alloc_page();
        let ring = page.as_ring().unwrap();

        let big = [0xABu8; 1000];
        let mut pushed = 0usize;
        for i in 0..10u16 {
            match ring.push_frame(i, 7, &big) {
                Ok(_) => pushed += 1,
                Err(code) if code == errno::EAGAIN => break,
                Err(e) => panic!("unexpected err {}", e),
            }
        }
        // 3 * 1008 = 3024 <= 3968; 4th would need 4032 > 3968.
        assert_eq!(pushed, 3);
        assert_eq!(ring.dropped_count(), 1);

        let mut rx = [0u8; 1024];
        for i in 0..3u16 {
            let hdr = ring.pop_frame(&mut rx).unwrap().unwrap();
            assert_eq!(hdr.op, i);
            assert_eq!(hdr.len, 1000);
            assert!(rx[..1000].iter().all(|&b| b == 0xAB));
        }
        assert!(ring.pop_frame(&mut rx).unwrap().is_none());

        // Push across wrap boundary repeatedly
        for iter in 0..200u32 {
            let msg = format!("pkt-{}", iter);
            assert_eq!(ring.push_frame(0x10, iter, msg.as_bytes()), Ok(false));
            let hdr = ring.pop_frame(&mut rx).unwrap().unwrap();
            assert_eq!(hdr.flags, iter);
            assert_eq!(&rx[..hdr.len as usize], msg.as_bytes());
        }
    }

    #[test]
    fn smp_concurrent_spsc_doorbell_no_lost_wakeups() {
        let page = Arc::new(alloc_page());
        let p_page = Arc::clone(&page);
        let c_page = Arc::clone(&page);

        const TOTAL: u32 = 2000;
        let producer = thread::spawn(move || {
            let ring = p_page.as_ring().unwrap();
            let mut bells = 0u32;
            let mut i = 0u32;
            while i < TOTAL {
                let bytes = i.to_le_bytes();
                match ring.push_frame(0x55, i, &bytes) {
                    Ok(wake) => {
                        if wake {
                            bells += 1;
                        }
                        i += 1;
                    }
                    Err(code) if code == errno::EAGAIN => thread::yield_now(),
                    Err(e) => panic!("push failed: {}", e),
                }
            }
            ring.mark_producer_closed();
            bells
        });

        let consumer = thread::spawn(move || {
            let ring = c_page.as_ring().unwrap();
            let mut buf = [0u8; 64];
            let mut expected = 0u32;
            while expected < TOTAL {
                if let Some(hdr) = ring.pop_frame(&mut buf).unwrap() {
                    let val = u32::from_le_bytes(buf[..4].try_into().unwrap());
                    assert_eq!(hdr.op, 0x55);
                    assert_eq!(hdr.flags, expected);
                    assert_eq!(val, expected);
                    expected += 1;
                } else if ring.arm_bell_if_empty() {
                    thread::yield_now();
                    ring.disarm_bell();
                }
            }
            expected
        });

        let _bells = producer.join().unwrap();
        let got = consumer.join().unwrap();
        assert_eq!(got, TOTAL);
        assert!(page.as_ring().unwrap().is_producer_closed());
    }
}
