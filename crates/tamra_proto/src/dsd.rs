// SPDX-License-Identifier: LicenseRef-Custom
// Copyright (c) 2026 Qtoom & Ameen. All rights reserved.

//! عقد الموزّع الديناميكي للخدمات (`dsd` — `Dynamic Service Dispatch`).
//!
//! يوفر ثلاثة مستويات للتخاطب فوق قدرات نواة `qet4`:
//! 1. **الرسم البياني للخدمات والأجيال (`Epoch`) وواجهات القدرات + حواجز الانتظار غير المتزامنة.**
//! 2. **حافلة المواضيع الهرمية والأحداث المحتفَظ بها (`Pub/Sub + Retained`) مع حماية الشارات.**
//! 3. **وساطة أنفاق الذاكرة المشتركة المباشرة (`DirectLane` — `ShmHandle + Doorbell Endpoint`).**

use crate::{MAX_SERVICE_NAME, MsgHeader};

pub const DSD_OP_HELLO: u16 = 0x0501;
pub const DSD_OP_REGISTER_NODE: u16 = 0x0502;
pub const DSD_OP_FIND: u16 = 0x0503;
pub const DSD_OP_AWAIT: u16 = 0x0504;
pub const DSD_OP_SUBSCRIBE: u16 = 0x0505;
pub const DSD_OP_UNSUBSCRIBE: u16 = 0x0506;
pub const DSD_OP_PUBLISH: u16 = 0x0507;
pub const DSD_OP_POLL_EVENT: u16 = 0x0508;
pub const DSD_OP_LANE_OPEN: u16 = 0x0509;
pub const DSD_OP_LANE_POLL: u16 = 0x050A;
pub const DSD_OP_LANE_ACCEPT: u16 = 0x050B;
pub const DSD_OP_LANE_CLOSE: u16 = 0x050C;
pub const DSD_OP_LANE_CLAIM: u16 = 0x050D;

pub const MAX_DSD_TOPIC: usize = 64;
pub const MAX_DSD_IFACE: usize = 48;
pub const MAX_DSD_PAYLOAD: usize = 256;
pub const MAX_AWAIT_TARGETS: usize = 4;

/// أعلام منشورات `DSD`
pub const DSD_FLAG_RETAINED: u32 = 1 << 0;
pub const DSD_FLAG_SYSTEM: u32 = 1 << 1;

/// أعلام الاشتراك في مواضيع `DSD`
pub const DSD_SUB_RETAINED: u32 = 1 << 0;
pub const DSD_SUB_PUSH_NOTIFY: u32 = 1 << 1;

/// سياسة التعامل مع امتلاء طابور المشترك (`OverflowPolicy`)
pub const DSD_OVERFLOW_DROP_OLDEST: u8 = 0;
pub const DSD_OVERFLOW_KEEP_LATEST: u8 = 1;
pub const DSD_OVERFLOW_FAIL_FULL: u8 = 2;

/// أعلام فتح الأنفاق المباشرة (`DirectLane`)
pub const DSD_LANE_FLAG_BIDIR: u32 = 1 << 0;
pub const DSD_LANE_FLAG_ASYNC: u32 = 1 << 1;

/// مصافحة فتح جلسة `DSD` (`32` بايت)
///
/// يمرّر الطالب `cap[0] = live_ro` (`CAP_READ`) لكشف خروج العميل (`EVT_PEER_CLOSED`).
/// ويردّ خادم `dsd` بـ `session_id` وبـ `cap[0] = push_ro` (`CAP_READ`) لإيقاظ `Waitset` العميل.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DsdHelloMsg {
    pub hdr: MsgHeader,
    pub kind: u16,
    pub flags: u16,
    pub reserved: u32,
    pub session_id: u64,
}

impl DsdHelloMsg {
    pub const fn new(kind: u16, flags: u16) -> Self {
        Self {
            hdr: MsgHeader::new(DSD_OP_HELLO, 0),
            kind,
            flags,
            reserved: 0,
            session_id: 0,
        }
    }

    pub const fn empty(status: i64) -> Self {
        Self {
            hdr: MsgHeader::new(DSD_OP_HELLO, status),
            kind: 0,
            flags: 0,
            reserved: 0,
            session_id: 0,
        }
    }
}

/// تسجيل عقدة خدمة أو الاستعلام عن خدمة/واجهة (`DSD_OP_REGISTER_NODE` / `DSD_OP_FIND`) (`120` بايت)
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DsdNodeMsg {
    pub hdr: MsgHeader,
    pub kind: u16,
    pub name_len: u8,
    pub iface_len: u8,
    pub epoch: u32,
    pub pid: u64,
    pub flags: u64,
    pub name: [u8; MAX_SERVICE_NAME],
    pub iface: [u8; MAX_DSD_IFACE],
}

impl DsdNodeMsg {
    pub fn new(op: u16, kind: u16, name: &[u8], iface: &[u8], flags: u64) -> Option<Self> {
        if name.len() > MAX_SERVICE_NAME || iface.len() > MAX_DSD_IFACE {
            return None;
        }
        if name.is_empty() && iface.is_empty() {
            return None;
        }
        let mut nbuf = [0u8; MAX_SERVICE_NAME];
        nbuf[..name.len()].copy_from_slice(name);
        let mut ibuf = [0u8; MAX_DSD_IFACE];
        ibuf[..iface.len()].copy_from_slice(iface);
        Some(Self {
            hdr: MsgHeader::new(op, 0),
            kind,
            name_len: name.len() as u8,
            iface_len: iface.len() as u8,
            epoch: 0,
            pid: 0,
            flags,
            name: nbuf,
            iface: ibuf,
        })
    }

    pub const fn empty(op: u16, status: i64) -> Self {
        Self {
            hdr: MsgHeader::new(op, status),
            kind: 0,
            name_len: 0,
            iface_len: 0,
            epoch: 0,
            pid: 0,
            flags: 0,
            name: [0; MAX_SERVICE_NAME],
            iface: [0; MAX_DSD_IFACE],
        }
    }

    pub fn name_bytes(&self) -> &[u8] {
        let n = (self.name_len as usize).min(MAX_SERVICE_NAME);
        &self.name[..n]
    }

    pub fn iface_bytes(&self) -> &[u8] {
        let n = (self.iface_len as usize).min(MAX_DSD_IFACE);
        &self.iface[..n]
    }
}

/// حاجز انتظار جاهزية قائمة خدمات دون Polling (`DSD_OP_AWAIT`) (`152` بايت)
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DsdAwaitMsg {
    pub hdr: MsgHeader,
    pub count: u8,
    pub _pad: [u8; 3],
    pub epoch_sum: u32,
    pub names: [[u8; MAX_SERVICE_NAME]; MAX_AWAIT_TARGETS],
}

impl DsdAwaitMsg {
    pub fn from_names(targets: &[&[u8]]) -> Option<Self> {
        if targets.is_empty() || targets.len() > MAX_AWAIT_TARGETS {
            return None;
        }
        let mut msg = Self {
            hdr: MsgHeader::new(DSD_OP_AWAIT, 0),
            count: targets.len() as u8,
            _pad: [0; 3],
            epoch_sum: 0,
            names: [[0; MAX_SERVICE_NAME]; MAX_AWAIT_TARGETS],
        };
        for (i, name) in targets.iter().enumerate() {
            if name.is_empty() || name.len() > MAX_SERVICE_NAME {
                return None;
            }
            msg.names[i][..name.len()].copy_from_slice(name);
        }
        Some(msg)
    }

    pub const fn empty(status: i64) -> Self {
        Self {
            hdr: MsgHeader::new(DSD_OP_AWAIT, status),
            count: 0,
            _pad: [0; 3],
            epoch_sum: 0,
            names: [[0; MAX_SERVICE_NAME]; MAX_AWAIT_TARGETS],
        }
    }

    pub fn target_name(&self, idx: usize) -> Option<&[u8]> {
        if idx >= (self.count as usize).min(MAX_AWAIT_TARGETS) {
            return None;
        }
        let raw = &self.names[idx];
        let len = raw.iter().position(|&b| b == 0).unwrap_or(MAX_SERVICE_NAME);
        if len == 0 {
            None
        } else {
            Some(&raw[..len])
        }
    }
}

/// طلب اشتراك أو إلغاء اشتراك بموضوع/نمط (`DSD_OP_SUBSCRIBE` / `DSD_OP_UNSUBSCRIBE`) (`96` بايت)
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DsdSubMsg {
    pub hdr: MsgHeader,
    pub topic_len: u8,
    pub overflow_policy: u8,
    pub _pad: [u8; 2],
    pub flags: u32,
    pub sub_id: u32,
    pub retained_queued: u32,
    pub topic: [u8; MAX_DSD_TOPIC],
}

impl DsdSubMsg {
    pub fn new(op: u16, topic: &[u8], flags: u32, overflow_policy: u8) -> Option<Self> {
        if topic.is_empty() || topic.len() > MAX_DSD_TOPIC {
            return None;
        }
        let mut tbuf = [0u8; MAX_DSD_TOPIC];
        tbuf[..topic.len()].copy_from_slice(topic);
        Some(Self {
            hdr: MsgHeader::new(op, 0),
            topic_len: topic.len() as u8,
            overflow_policy,
            _pad: [0; 2],
            flags,
            sub_id: 0,
            retained_queued: 0,
            topic: tbuf,
        })
    }

    pub const fn empty(op: u16, status: i64) -> Self {
        Self {
            hdr: MsgHeader::new(op, status),
            topic_len: 0,
            overflow_policy: 0,
            _pad: [0; 2],
            flags: 0,
            sub_id: 0,
            retained_queued: 0,
            topic: [0; MAX_DSD_TOPIC],
        }
    }

    pub fn topic_bytes(&self) -> &[u8] {
        let n = (self.topic_len as usize).min(MAX_DSD_TOPIC);
        &self.topic[..n]
    }
}

/// حدث ثنائي منشور أو مستلَم عبر حافلة `DSD` (`DSD_OP_PUBLISH` / `DSD_OP_POLL_EVENT`) (`376` بايت)
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DsdEventMsg {
    pub hdr: MsgHeader,
    pub topic_len: u8,
    pub _pad0: u8,
    pub payload_len: u16,
    pub flags: u32,
    pub seq: u64,
    pub timestamp_ns: u64,
    pub sender_badge: u64,
    pub epoch: u32,
    pub _pad1: u32,
    pub topic: [u8; MAX_DSD_TOPIC],
    pub payload: [u8; MAX_DSD_PAYLOAD],
}

impl DsdEventMsg {
    pub fn publish(topic: &[u8], payload: &[u8], flags: u32) -> Option<Self> {
        if topic.is_empty() || topic.len() > MAX_DSD_TOPIC || payload.len() > MAX_DSD_PAYLOAD {
            return None;
        }
        let mut tbuf = [0u8; MAX_DSD_TOPIC];
        tbuf[..topic.len()].copy_from_slice(topic);
        let mut pbuf = [0u8; MAX_DSD_PAYLOAD];
        pbuf[..payload.len()].copy_from_slice(payload);
        Some(Self {
            hdr: MsgHeader::new(DSD_OP_PUBLISH, 0),
            topic_len: topic.len() as u8,
            _pad0: 0,
            payload_len: payload.len() as u16,
            flags,
            seq: 0,
            timestamp_ns: 0,
            sender_badge: 0,
            epoch: 0,
            _pad1: 0,
            topic: tbuf,
            payload: pbuf,
        })
    }

    pub const fn empty(op: u16, status: i64) -> Self {
        Self {
            hdr: MsgHeader::new(op, status),
            topic_len: 0,
            _pad0: 0,
            payload_len: 0,
            flags: 0,
            seq: 0,
            timestamp_ns: 0,
            sender_badge: 0,
            epoch: 0,
            _pad1: 0,
            topic: [0; MAX_DSD_TOPIC],
            payload: [0; MAX_DSD_PAYLOAD],
        }
    }

    pub fn topic_bytes(&self) -> &[u8] {
        let n = (self.topic_len as usize).min(MAX_DSD_TOPIC);
        &self.topic[..n]
    }

    pub fn payload_bytes(&self) -> &[u8] {
        let n = (self.payload_len as usize).min(MAX_DSD_PAYLOAD);
        &self.payload[..n]
    }
}

/// طلب/عرض/قبول/إغلاق نفق ذاكرة مشتركة مباشر (`DirectLane`) (`128` بايت)
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DsdLaneMsg {
    pub hdr: MsgHeader,
    pub target_len: u8,
    pub iface_len: u8,
    pub pages_per_dir: u8,
    pub accepted: u8,
    pub flags: u32,
    pub lane_id: u64,
    pub tx_page_off: u16,
    pub rx_page_off: u16,
    pub shm_pages: u16,
    pub _pad: u16,
    pub peer_badge: u64,
    pub target: [u8; MAX_SERVICE_NAME],
    pub iface: [u8; MAX_DSD_IFACE],
}

impl DsdLaneMsg {
    pub fn open_request(target: &[u8], iface: &[u8], pages_per_dir: u8, bidir: bool) -> Option<Self> {
        if target.len() > MAX_SERVICE_NAME || iface.len() > MAX_DSD_IFACE {
            return None;
        }
        if target.is_empty() && iface.is_empty() {
            return None;
        }
        if pages_per_dir == 0 || pages_per_dir > 4 {
            return None;
        }
        let mut tbuf = [0u8; MAX_SERVICE_NAME];
        tbuf[..target.len()].copy_from_slice(target);
        let mut ibuf = [0u8; MAX_DSD_IFACE];
        ibuf[..iface.len()].copy_from_slice(iface);
        Some(Self {
            hdr: MsgHeader::new(DSD_OP_LANE_OPEN, 0),
            target_len: target.len() as u8,
            iface_len: iface.len() as u8,
            pages_per_dir,
            accepted: 0,
            flags: if bidir { DSD_LANE_FLAG_BIDIR } else { 0 },
            lane_id: 0,
            tx_page_off: 0,
            rx_page_off: 0,
            shm_pages: 0,
            _pad: 0,
            peer_badge: 0,
            target: tbuf,
            iface: ibuf,
        })
    }

    pub const fn empty(op: u16, status: i64) -> Self {
        Self {
            hdr: MsgHeader::new(op, status),
            target_len: 0,
            iface_len: 0,
            pages_per_dir: 0,
            accepted: 0,
            flags: 0,
            lane_id: 0,
            tx_page_off: 0,
            rx_page_off: 0,
            shm_pages: 0,
            _pad: 0,
            peer_badge: 0,
            target: [0; MAX_SERVICE_NAME],
            iface: [0; MAX_DSD_IFACE],
        }
    }

    pub fn target_bytes(&self) -> &[u8] {
        let n = (self.target_len as usize).min(MAX_SERVICE_NAME);
        &self.target[..n]
    }

    pub fn iface_bytes(&self) -> &[u8] {
        let n = (self.iface_len as usize).min(MAX_DSD_IFACE);
        &self.iface[..n]
    }
}

const _: () = {
    assert!(core::mem::size_of::<DsdHelloMsg>() == 32);
    assert!(core::mem::size_of::<DsdNodeMsg>() == 120);
    assert!(core::mem::size_of::<DsdAwaitMsg>() == 152);
    assert!(core::mem::size_of::<DsdSubMsg>() == 96);
    assert!(core::mem::size_of::<DsdEventMsg>() == 376);
    assert!(core::mem::size_of::<DsdLaneMsg>() == 128);
};
