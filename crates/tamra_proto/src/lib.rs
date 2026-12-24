// SPDX-License-Identifier: LicenseRef-Custom
// Copyright (c) 2026 Qtoom & Ameen. All rights reserved.

//! # tamra_proto — عقود وبروتوكولات التخاطب بين خدمات نظام «تمرة»
//!
//! حزمة `no_std` خالصة تعتمد فقط على [`qet4_abi`] وتوفّر هياكل الرسائل الثابتة (`#[repr(C)]`)
//! لكلٍ من مدير الخدمات (`registry`)، العرض (`display`)، التدفق (`stream`)، ونظام الملفات (`vfs`).

#![no_std]

pub mod display;
pub mod dsd;
pub mod input;
pub mod registry;
pub mod vfs;

pub use registry::*;

pub const BOOT_HANDSHAKE_MAGIC: u32 = 0x544D_5242; // "TMRB"
pub const IPC_MSG_MAGIC: u32 = 0x544D_5250; // "TMRP"
pub const PROTO_VERSION: u16 = 1;
pub const MAX_SERVICE_NAME: usize = 32;

/// شارات موثوقة وعمليات إدارة داخلية عبر الـ IPC
pub const BADGE_SUPERVISOR: u64 = 0x5550_5652_0000_0001; // "UPVR"
pub const BADGE_CLIENT_PREFIX: u64 = 0x434C_4900_0000_0000; // "CLI"
pub const BADGE_ADMIN_PREFIX: u64 = 0x4144_4D00_0000_0000; // "ADM"
pub const BADGE_PREFIX_MASK: u64 = 0xFFFF_FFFF_0000_0000;

pub const SYS_OP_INSPECT: u16 = 0x00FC;
pub const SYS_OP_SLEEP: u16 = 0x00FD;
pub const SYS_OP_WAKE: u16 = 0x00FE;
pub const SYS_OP_SHUTDOWN: u16 = 0x00FF;

#[inline]
pub const fn is_admin_badge(badge: u64) -> bool {
    badge == BADGE_SUPERVISOR || (badge & BADGE_PREFIX_MASK) == BADGE_ADMIN_PREFIX
}

/// أعلام الإمكانات الممنوحة أثناء تسليم الإقلاع من `init` إلى الخدمة الوليدة
pub const BOOT_FLAG_LOG_IO: u64 = 1 << 0;
pub const BOOT_FLAG_FB_CAP: u64 = 1 << 1;
pub const BOOT_FLAG_KBD_CAP: u64 = 1 << 2;
pub const BOOT_FLAG_PCI_CAPS: u64 = 1 << 3;
pub const BOOT_FLAG_SHM_RO: u64 = 1 << 4;
pub const BOOT_FLAG_MOUSE_CAP: u64 = 1 << 5;
pub const BOOT_FLAG_ADMIN: u64 = 1 << 6;

pub const TELEMETRY_FLAG_AWAKE: u32 = 1 << 0;
pub const TELEMETRY_FLAG_SLEEPING: u32 = 1 << 1;

/// بطاقة فحص/مراقبة قياسية تعكس الحالة الداخلية للخدمة دون كسر عزلتها (`48` بايت)
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ServiceTelemetryMsg {
    pub hdr: MsgHeader,
    pub kind: u16,
    pub _pad: u16,
    pub power_flags: u32,
    pub active_objects: u32,
    pub metric_aux: u32,
    pub ops_count: u64,
    pub secondary_count: u64,
}

impl ServiceTelemetryMsg {
    pub const fn empty(kind: u16, status: i64) -> Self {
        Self {
            hdr: MsgHeader::new(SYS_OP_INSPECT, status),
            kind,
            _pad: 0,
            power_flags: 0,
            active_objects: 0,
            metric_aux: 0,
            ops_count: 0,
            secondary_count: 0,
        }
    }
}

/// رسالة التسليم الأولى (`BootHandshake`) عبر صندوق النواة لنداء `SYS_SPAWN` (`48` بايت)
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BootHandshake {
    pub magic: u32,
    pub version: u16,
    pub service_kind: u16,
    pub self_pid: u64,
    pub registry_ep_cap: u64,
    pub shm_cap: u64,
    pub flags: u64,
    /// رقم محاولة التشغيل أو معامل إضافي يُمرّر من مدير الخدمات (0 = الإقلاع الأول، >=1 = إعادة تشغيل)
    pub arg0: u64,
}

impl BootHandshake {
    pub const fn empty() -> Self {
        Self {
            magic: BOOT_HANDSHAKE_MAGIC,
            version: PROTO_VERSION,
            service_kind: 0,
            self_pid: 0,
            registry_ep_cap: u64::MAX,
            shm_cap: u64::MAX,
            flags: 0,
            arg0: 0,
        }
    }

    pub const fn is_valid(&self) -> bool {
        self.magic == BOOT_HANDSHAKE_MAGIC && self.version == PROTO_VERSION && self.self_pid != 0
    }
}

/// الترويسة الموحدة لجميع رسائل IPC في تمرة (`16` بايت)
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MsgHeader {
    pub magic: u32,
    pub op: u16,
    pub flags: u16,
    pub status: i64,
}

impl MsgHeader {
    pub const fn new(op: u16, status: i64) -> Self {
        Self {
            magic: IPC_MSG_MAGIC,
            op,
            flags: 0,
            status,
        }
    }

    pub const fn is_valid(&self) -> bool {
        self.magic == IPC_MSG_MAGIC
    }
}

/// عمليات بروتوكول التدفق والطرفية (`stream`)
pub const STREAM_OP_WRITE: u16 = 0x101;
pub const STREAM_OP_READ: u16 = 0x102;
pub const STREAM_OP_INFO: u16 = 0x103;

/// ترويسة طلبات/ردود التدفق (`24` بايت)
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StreamMsgHeader {
    pub hdr: MsgHeader,
    pub count: u32,
    pub _pad: u32,
}

/// عمليات بروتوكول ملفات النظام الافتراضي (`vfs` — المصدر الوحيد في [`vfs`])
pub use vfs::{
    VFS_OP_CLOSE, VFS_OP_OPEN, VFS_OP_READ, VFS_OP_READDIR, VFS_OP_STAT, VFS_OP_WRITE,
};

/// نسخ بنية POD بأمان إلى شريحة بايتات وإرجاع عدد البايتات المكتوبة
pub fn encode_pod<T: Copy>(val: &T, out: &mut [u8]) -> Option<usize> {
    let sz = core::mem::size_of::<T>();
    if out.len() < sz {
        return None;
    }
    // SAFETY: `val` is a valid initialized `Copy` POD value and `out` has at least `sz` writable bytes.
    unsafe {
        core::ptr::copy_nonoverlapping((val as *const T) as *const u8, out.as_mut_ptr(), sz);
    }
    Some(sz)
}

/// قراءة بنية POD بأمان من شريحة بايتات دون افتراض محاذاة الشريحة
pub fn decode_pod<T: Copy>(src: &[u8]) -> Option<T> {
    let sz = core::mem::size_of::<T>();
    if src.len() < sz {
        return None;
    }
    // SAFETY: `src` contains at least `sz` readable bytes and `read_unaligned` handles arbitrary slice alignment.
    let val = unsafe { core::ptr::read_unaligned(src.as_ptr() as *const T) };
    Some(val)
}

const _: () = {
    assert!(core::mem::size_of::<BootHandshake>() == 48);
    assert!(core::mem::size_of::<MsgHeader>() == 16);
    assert!(core::mem::size_of::<StreamMsgHeader>() == 24);
    assert!(core::mem::size_of::<ServiceTelemetryMsg>() == 48);
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_registry_name_msg() {
        let req = RegistryNameMsg::new(REG_OP_REGISTER, ServiceKind::Display, b"display").unwrap();
        let mut buf = [0u8; 64];
        let n = encode_pod(&req, &mut buf).unwrap();
        assert_eq!(n, 56);
        let decoded_aligned: RegistryNameMsg = decode_pod(&buf[..n]).unwrap();
        assert_eq!(decoded_aligned, req);
        assert_eq!(decoded_aligned.name_bytes(), b"display");
    }

    #[test]
    fn roundtrip_display_and_status_structs() {
        let mut st = RegistryStatusMsg::empty(0);
        st.activation_mode = ActivationMode::OnDemand as u8;
        let mut buf = [0u8; 96];
        let n = encode_pod(&st, &mut buf).unwrap();
        assert_eq!(n, 80);
        let dec: RegistryStatusMsg = decode_pod(&buf[..n]).unwrap();
        assert_eq!(dec, st);
        assert_eq!(ActivationMode::from_u8(dec.activation_mode), Some(ActivationMode::OnDemand));

        let mut tel = ServiceTelemetryMsg::empty(ServiceKind::Display as u16, 0);
        tel.power_flags = TELEMETRY_FLAG_AWAKE;
        tel.active_objects = 3;
        let nt = encode_pod(&tel, &mut buf).unwrap();
        assert_eq!(nt, 48);
        let dec_t: ServiceTelemetryMsg = decode_pod(&buf[..nt]).unwrap();
        assert_eq!(dec_t, tel);
        assert!(is_admin_badge(BADGE_SUPERVISOR));
        assert!(is_admin_badge(BADGE_ADMIN_PREFIX | 105));
        assert!(!is_admin_badge(BADGE_CLIENT_PREFIX | 105));

        let rect = display::SurfaceRectMsg::commit(3, 10, 20, 100, 40);
        let n2 = encode_pod(&rect, &mut buf).unwrap();
        assert_eq!(n2, 32);
        let dec2: display::SurfaceRectMsg = decode_pod(&buf[..n2]).unwrap();
        assert_eq!(dec2, rect);

        let props = display::SurfacePropsMsg::new(
            display::DISPLAY_OP_CREATE_SURFACE,
            0,
            50,
            60,
            320,
            200,
            display::SURFACE_FLAG_VISIBLE | display::SURFACE_FLAG_DECORATED,
        );
        let n3 = encode_pod(&props, &mut buf).unwrap();
        assert_eq!(n3, 40);
        let dec3: display::SurfacePropsMsg = decode_pod(&buf[..n3]).unwrap();
        assert_eq!(dec3, props);
    }

    #[test]
    fn reject_oversized_or_empty_name() {
        assert!(RegistryNameMsg::new(REG_OP_LOOKUP, ServiceKind::App, b"").is_none());
        let too_long = [b'a'; MAX_SERVICE_NAME + 1];
        assert!(RegistryNameMsg::new(REG_OP_LOOKUP, ServiceKind::App, &too_long).is_none());
    }

    #[test]
    fn roundtrip_input_structs() {
        let mut buf = [0u8; 64];
        let ev = input::InputEventMsg::key(true, 0x1E, b'a', input::INPUT_MOD_SHIFT, false);
        let n = encode_pod(&ev, &mut buf).unwrap();
        assert_eq!(n, 32);
        let dec: input::InputEventMsg = decode_pod(&buf[..n]).unwrap();
        assert_eq!(dec, ev);

        let b = input::PointerBoundsMsg::new(1024, 768);
        let n2 = encode_pod(&b, &mut buf).unwrap();
        assert_eq!(n2, 24);
        let dec2: input::PointerBoundsMsg = decode_pod(&buf[..n2]).unwrap();
        assert_eq!(dec2, b);
    }

    #[test]
    fn roundtrip_vfs_structs() {
        let mut buf = [0u8; 256];
        let p = vfs::VfsPathMsg::new(vfs::VFS_OP_OPEN, vfs::VFS_O_READ, b"/etc/hostname").unwrap();
        let n = encode_pod(&p, &mut buf).unwrap();
        assert_eq!(n, 152);
        let dp: vfs::VfsPathMsg = decode_pod(&buf[..n]).unwrap();
        assert_eq!(dp.path_bytes(), b"/etc/hostname");

        let fd_msg = vfs::VfsFdMsg::new(vfs::VFS_OP_WRITE, 3, 0, 12, 5);
        let nf = encode_pod(&fd_msg, &mut buf).unwrap();
        assert_eq!(nf, 40);
        assert_eq!(decode_pod::<vfs::VfsFdMsg>(&buf[..nf]).unwrap(), fd_msg);

        let st = vfs::VfsStatMsg::empty(0);
        assert_eq!(encode_pod(&st, &mut buf).unwrap(), 40);
        let de = vfs::VfsDirentMsg::empty(0);
        assert_eq!(encode_pod(&de, &mut buf).unwrap(), 80);
    }

    #[test]
    fn roundtrip_dsd_structs() {
        let mut buf = [0u8; 512];
        let hello = dsd::DsdHelloMsg::new(ServiceKind::App as u16, 1);
        assert_eq!(encode_pod(&hello, &mut buf).unwrap(), 32);

        let node = dsd::DsdNodeMsg::new(
            dsd::DSD_OP_REGISTER_NODE,
            ServiceKind::Vfs as u16,
            b"vfs",
            b"tamra.vfs.v1",
            0x11,
        )
        .unwrap();
        let nn = encode_pod(&node, &mut buf).unwrap();
        assert_eq!(nn, 120);
        let dnode: dsd::DsdNodeMsg = decode_pod(&buf[..nn]).unwrap();
        assert_eq!(dnode.name_bytes(), b"vfs");
        assert_eq!(dnode.iface_bytes(), b"tamra.vfs.v1");

        let aw = dsd::DsdAwaitMsg::from_names(&[b"display", b"input", b"vfs"]).unwrap();
        let na = encode_pod(&aw, &mut buf).unwrap();
        assert_eq!(na, 152);
        let daw: dsd::DsdAwaitMsg = decode_pod(&buf[..na]).unwrap();
        assert_eq!(daw.target_name(0), Some(&b"display"[..]));
        assert_eq!(daw.target_name(2), Some(&b"vfs"[..]));
        assert_eq!(daw.target_name(3), None);

        let sub = dsd::DsdSubMsg::new(
            dsd::DSD_OP_SUBSCRIBE,
            b"power.*",
            dsd::DSD_SUB_RETAINED,
            dsd::DSD_OVERFLOW_DROP_OLDEST,
        )
        .unwrap();
        assert_eq!(encode_pod(&sub, &mut buf).unwrap(), 96);

        let ev = dsd::DsdEventMsg::publish(b"power.state", b"awake", dsd::DSD_FLAG_RETAINED).unwrap();
        let ne = encode_pod(&ev, &mut buf).unwrap();
        assert_eq!(ne, 376);
        let dev: dsd::DsdEventMsg = decode_pod(&buf[..ne]).unwrap();
        assert_eq!(dev.topic_bytes(), b"power.state");
        assert_eq!(dev.payload_bytes(), b"awake");

        let lane = dsd::DsdLaneMsg::open_request(b"vfs", b"tamra.vfs.v1", 1, true).unwrap();
        let nl = encode_pod(&lane, &mut buf).unwrap();
        assert_eq!(nl, 128);
        let dlane: dsd::DsdLaneMsg = decode_pod(&buf[..nl]).unwrap();
        assert_eq!(dlane.target_bytes(), b"vfs");
        assert_eq!(dlane.iface_bytes(), b"tamra.vfs.v1");
    }
}
