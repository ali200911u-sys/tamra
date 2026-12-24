// SPDX-License-Identifier: LicenseRef-Custom
// Copyright (c) 2026 Qtoom & Ameen. All rights reserved.

//! عقود وبروتوكول مسجل ومدير الخدمات (`init` ServiceRegistry & Supervisor).

use crate::{MAX_SERVICE_NAME, MsgHeader};

/// تصنيف الخدمة ضمن معمارية نظام تمرة
#[repr(u16)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ServiceKind {
    App = 0,
    Console = 1,
    Vfs = 2,
    Storage = 3,
    Net = 4,
    Display = 5,
    Probe = 6,
    Input = 7,
    Updater = 8,
    Usb = 9,
    Audio = 10,
    Power = 11,
    Dispatch = 12,
}

impl ServiceKind {
    pub const fn from_u16(raw: u16) -> Option<Self> {
        match raw {
            0 => Some(Self::App),
            1 => Some(Self::Console),
            2 => Some(Self::Vfs),
            3 => Some(Self::Storage),
            4 => Some(Self::Net),
            5 => Some(Self::Display),
            6 => Some(Self::Probe),
            7 => Some(Self::Input),
            8 => Some(Self::Updater),
            9 => Some(Self::Usb),
            10 => Some(Self::Audio),
            11 => Some(Self::Power),
            12 => Some(Self::Dispatch),
            _ => None,
        }
    }
}

/// حالة دورة حياة الخدمة تحت إشراف [`init`]
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ServiceState {
    Stopped = 0,
    Starting = 1,
    Running = 2,
    Ready = 3,
    Failed = 4,
}

impl ServiceState {
    pub const fn from_u8(raw: u8) -> Option<Self> {
        match raw {
            0 => Some(Self::Stopped),
            1 => Some(Self::Starting),
            2 => Some(Self::Running),
            3 => Some(Self::Ready),
            4 => Some(Self::Failed),
            _ => None,
        }
    }
}

/// سياسة إعادة التشغيل التلقائي عند خروج الخدمة
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RestartPolicy {
    Never = 0,
    OnFailure = 1,
    Always = 2,
}

impl RestartPolicy {
    pub const fn from_u8(raw: u8) -> Option<Self> {
        match raw {
            0 => Some(Self::Never),
            1 => Some(Self::OnFailure),
            2 => Some(Self::Always),
            _ => None,
        }
    }
}

/// وضع التفعيل للخدمة: فوري مع الإقلاع أم عند الطلب فقط (`OnDemand`)
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActivationMode {
    Eager = 0,
    OnDemand = 1,
}

impl ActivationMode {
    pub const fn from_u8(raw: u8) -> Option<Self> {
        match raw {
            0 => Some(Self::Eager),
            1 => Some(Self::OnDemand),
            _ => None,
        }
    }
}

/// عمليات مسجّل ومدير الخدمات (`init`)
pub const REG_OP_PING: u16 = 1;
pub const REG_OP_REGISTER: u16 = 2;
pub const REG_OP_LOOKUP: u16 = 3;
pub const REG_OP_LIST_COUNT: u16 = 4;
pub const REG_OP_LIST_GET: u16 = 5;
pub const REG_OP_READY: u16 = 6;
pub const REG_OP_STATUS: u16 = 7;
pub const REG_OP_START: u16 = 8;
pub const REG_OP_STOP: u16 = 9;
pub const REG_OP_RESTART: u16 = 10;
pub const REG_OP_MANAGED_COUNT: u16 = 11;
pub const REG_OP_MANAGED_GET: u16 = 12;
pub const REG_OP_GET_INITRD: u16 = 13;

/// طلب تسجيل أو استعلام أو تحكم إداري باسم الخدمة (`56` بايت)
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RegistryNameMsg {
    pub hdr: MsgHeader,
    pub kind: u16,
    pub name_len: u8,
    pub _pad: [u8; 5],
    pub name: [u8; MAX_SERVICE_NAME],
}

impl RegistryNameMsg {
    pub fn new(op: u16, kind: ServiceKind, name: &[u8]) -> Option<Self> {
        if name.is_empty() || name.len() > MAX_SERVICE_NAME {
            return None;
        }
        let mut buf = [0u8; MAX_SERVICE_NAME];
        buf[..name.len()].copy_from_slice(name);
        Some(Self {
            hdr: MsgHeader::new(op, 0),
            kind: kind as u16,
            name_len: name.len() as u8,
            _pad: [0; 5],
            name: buf,
        })
    }

    pub fn name_bytes(&self) -> &[u8] {
        let n = (self.name_len as usize).min(MAX_SERVICE_NAME);
        &self.name[..n]
    }
}

/// رد من `init` يحمل حالة العملية، المعرفات أو معلومات خدمة (`72` بايت)
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RegistryReplyMsg {
    pub hdr: MsgHeader,
    pub pid: u64,
    pub badge: u64,
    pub count_or_extra: u64,
    pub name: [u8; MAX_SERVICE_NAME],
}

impl RegistryReplyMsg {
    pub const fn empty(op: u16, status: i64) -> Self {
        Self {
            hdr: MsgHeader::new(op, status),
            pid: 0,
            badge: 0,
            count_or_extra: 0,
            name: [0; MAX_SERVICE_NAME],
        }
    }
}

/// بطاقة حالة خدمة مُدارة من استعلام `REG_OP_STATUS` / `REG_OP_MANAGED_GET` (`80` بايت)
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RegistryStatusMsg {
    pub hdr: MsgHeader,
    pub pid: u64,
    pub restarts: u32,
    pub kind: u16,
    pub state: u8,
    pub restart_policy: u8,
    pub name_len: u8,
    pub published: u8,
    pub activation_mode: u8,
    pub _pad: [u8; 5],
    pub uptime_ns: u64,
    pub name: [u8; MAX_SERVICE_NAME],
}

impl RegistryStatusMsg {
    pub const fn empty(status: i64) -> Self {
        Self {
            hdr: MsgHeader::new(REG_OP_STATUS, status),
            pid: 0,
            restarts: 0,
            kind: 0,
            state: 0,
            restart_policy: 0,
            name_len: 0,
            published: 0,
            activation_mode: 0,
            _pad: [0; 5],
            uptime_ns: 0,
            name: [0; MAX_SERVICE_NAME],
        }
    }

    pub fn name_bytes(&self) -> &[u8] {
        let n = (self.name_len as usize).min(MAX_SERVICE_NAME);
        &self.name[..n]
    }
}

const _: () = {
    assert!(core::mem::size_of::<RegistryNameMsg>() == 56);
    assert!(core::mem::size_of::<RegistryReplyMsg>() == 72);
    assert!(core::mem::size_of::<RegistryStatusMsg>() == 80);
};
