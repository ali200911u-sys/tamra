// SPDX-License-Identifier: LicenseRef-Custom
// Copyright (c) 2026 Qtoom & Ameen. All rights reserved.

//! حافلة الخادم (`ServiceServer`) التي تدمج `EndpointObj` مع `Waitset` وتستجيب لنداءات `init`.

use alloc::vec;
use alloc::vec::Vec;
use libtamra::ipc::{Endpoint, RecvMeta};
use libtamra::waitset::Waitset;
use qet4_abi::errno;
use qet4_abi::syscall::{
    EVT_IRQ, EVT_PEER_CLOSED, EVT_PROC_EXIT, EVT_READABLE, EVT_SIGNAL, MAX_IPC_DATA_BYTES,
    UserWaitEvent,
};
use tamra_proto::{
    BADGE_SUPERVISOR, MAX_SERVICE_NAME, MsgHeader, SYS_OP_INSPECT, SYS_OP_SHUTDOWN, SYS_OP_SLEEP,
    SYS_OP_WAKE, ServiceKind, is_admin_badge,
};

use crate::client::RegistryClient;
use crate::codec::{IpcResult, pack_pod, parse_header};

pub const WS_KEY_SERVICE_EP: u64 = 1;
pub const WS_KEY_USER_BASE: u64 = 0x100;

/// حدث وارد لخادم الخدمة عبر حلقة [`ServiceServer`].
pub enum ServerEvent<'a> {
    Request {
        op: u16,
        flags: u16,
        payload: &'a [u8],
        meta: RecvMeta,
    },
    Inspect {
        meta: RecvMeta,
    },
    Sleep {
        meta: RecvMeta,
    },
    Wake {
        meta: RecvMeta,
    },
    EndpointReadable {
        key: u64,
        ep_id: u64,
    },
    PeerClosed {
        key: u64,
        ep_id: u64,
    },
    Irq {
        key: u64,
        vector: u8,
    },
    ProcessExit {
        key: u64,
        pid: u64,
    },
    Signal {
        key: u64,
        bits: u64,
    },
    Timeout,
    Shutdown,
}

/// خادم موحد لخدمات نظام تمرة يدير نقطة النهاية ومجمّع الانتظار والتسجيل عند `init`.
pub struct ServiceServer {
    ep: Endpoint,
    ws: Waitset,
    rx_buf: Vec<u8>,
    name: [u8; MAX_SERVICE_NAME],
    name_len: u8,
    kind: ServiceKind,
}

impl ServiceServer {
    /// إنشاء خادم، تسجيله في `ServiceRegistry` وإعلان جاهزيته تلقائياً.
    pub fn publish(reg: &RegistryClient, name: &[u8], kind: ServiceKind) -> IpcResult<Self> {
        if name.is_empty() || name.len() > MAX_SERVICE_NAME {
            return Err(errno::EINVAL);
        }
        let ep = Endpoint::create()?;
        let ws = Waitset::create()?;
        ws.add_endpoint(ep.cap_slot(), WS_KEY_SERVICE_EP)?;

        reg.register(name, kind, &ep)?;
        reg.mark_ready(name, kind)?;

        let mut name_arr = [0u8; MAX_SERVICE_NAME];
        name_arr[..name.len()].copy_from_slice(name);
        Ok(Self {
            ep,
            ws,
            rx_buf: vec![0u8; MAX_IPC_DATA_BYTES],
            name: name_arr,
            name_len: name.len() as u8,
            kind,
        })
    }

    pub fn name_bytes(&self) -> &[u8] {
        &self.name[..self.name_len as usize]
    }

    pub const fn kind(&self) -> ServiceKind {
        self.kind
    }

    pub const fn endpoint(&self) -> &Endpoint {
        &self.ep
    }

    pub const fn waitset(&self) -> &Waitset {
        &self.ws
    }

    pub fn add_endpoint(&self, ep_cap_slot: u64, key: u64) -> IpcResult<()> {
        if key < WS_KEY_USER_BASE {
            return Err(errno::EINVAL);
        }
        self.ws.add_endpoint(ep_cap_slot, key)
    }

    pub fn del_endpoint(&self, ep_cap_slot: u64) -> IpcResult<()> {
        self.ws.del_endpoint(ep_cap_slot)
    }

    pub fn add_irq(&self, irq: u64, key: u64) -> IpcResult<()> {
        if key < WS_KEY_USER_BASE {
            return Err(errno::EINVAL);
        }
        self.ws.add_irq(irq, key)
    }

    pub fn add_signal(&self, mask: u64, key: u64) -> IpcResult<()> {
        if key < WS_KEY_USER_BASE {
            return Err(errno::EINVAL);
        }
        self.ws.add_signal(mask, key)
    }

    /// انتظار وتصريف أحداث `Waitset` ورسائل `EndpointObj` في دورة واحدة.
    /// أي طلب `SYS_OP_SHUTDOWN` قادم بشارة [`BADGE_SUPERVISOR`] يوقف الخادم بأمان.
    pub fn dispatch_once<F>(&mut self, timeout_ns: u64, mut handler: F) -> IpcResult<bool>
    where
        F: FnMut(ServerEvent<'_>),
    {
        let mut events = [UserWaitEvent::zeroed(); 16];
        let count = match self.ws.wait(&mut events, timeout_ns) {
            Ok(c) => c,
            Err(code) if code == errno::ETIMEDOUT => {
                handler(ServerEvent::Timeout);
                return Ok(true);
            }
            Err(code) if code == errno::EINTR => return Ok(true),
            Err(e) => return Err(e),
        };

        for ev in events[..count].iter() {
            if ev.key == WS_KEY_SERVICE_EP && (ev.events & EVT_READABLE) != 0 {
                loop {
                    let meta = match self.ep.try_recv(&mut self.rx_buf) {
                        Ok(m) => m,
                        Err(code) if code == errno::ETIMEDOUT || code == errno::EAGAIN => break,
                        Err(code) if code == errno::EPIPE => return Ok(false),
                        Err(e) => return Err(e),
                    };
                    let payload = &self.rx_buf[..meta.data_len];
                    let Ok(hdr) = parse_header(payload) else {
                        if meta.reply_token != 0 {
                            let _ = Self::reply_status(meta.reply_token, 0, errno::EINVAL);
                        }
                        continue;
                    };
                    match hdr.op {
                        SYS_OP_SHUTDOWN => {
                            if meta.badge == BADGE_SUPERVISOR {
                                if meta.reply_token != 0 {
                                    let _ = Self::reply_status(meta.reply_token, SYS_OP_SHUTDOWN, 0);
                                }
                                handler(ServerEvent::Shutdown);
                                return Ok(false);
                            }
                            if meta.reply_token != 0 {
                                let _ = Self::reply_status(meta.reply_token, SYS_OP_SHUTDOWN, errno::EACCES);
                            }
                        }
                        SYS_OP_INSPECT => handler(ServerEvent::Inspect { meta }),
                        SYS_OP_SLEEP | SYS_OP_WAKE => {
                            if !is_admin_badge(meta.badge) {
                                if meta.reply_token != 0 {
                                    let _ = Self::reply_status(meta.reply_token, hdr.op, errno::EACCES);
                                }
                            } else if hdr.op == SYS_OP_SLEEP {
                                handler(ServerEvent::Sleep { meta });
                            } else {
                                handler(ServerEvent::Wake { meta });
                            }
                        }
                        _ => handler(ServerEvent::Request {
                            op: hdr.op,
                            flags: hdr.flags,
                            payload,
                            meta,
                        }),
                    }
                }
            } else {
                if ev.key >= WS_KEY_USER_BASE && (ev.events & EVT_READABLE) != 0 {
                    handler(ServerEvent::EndpointReadable {
                        key: ev.key,
                        ep_id: ev.data,
                    });
                }
                if (ev.events & EVT_PEER_CLOSED) != 0 && ev.key >= WS_KEY_USER_BASE {
                    handler(ServerEvent::PeerClosed {
                        key: ev.key,
                        ep_id: ev.data,
                    });
                } else if (ev.events & EVT_IRQ) != 0 {
                    handler(ServerEvent::Irq {
                        key: ev.key,
                        vector: ev.data as u8,
                    });
                } else if (ev.events & EVT_PROC_EXIT) != 0 {
                    handler(ServerEvent::ProcessExit {
                        key: ev.key,
                        pid: ev.data,
                    });
                } else if (ev.events & EVT_SIGNAL) != 0 {
                    handler(ServerEvent::Signal {
                        key: ev.key,
                        bits: ev.data,
                    });
                }
            }
        }
        Ok(true)
    }

    pub fn reply_pod<T: Copy>(reply_token: u64, msg: &T, caps: &[u64]) -> IpcResult<()> {
        if reply_token == 0 {
            return Ok(());
        }
        let mut buf = [0u8; 512];
        let n = pack_pod(msg, &mut buf)?;
        Endpoint::reply(reply_token, &buf[..n], caps)
    }

    pub fn reply_bytes(reply_token: u64, bytes: &[u8], caps: &[u64]) -> IpcResult<()> {
        if reply_token == 0 {
            return Ok(());
        }
        if bytes.len() > MAX_IPC_DATA_BYTES {
            return Err(errno::EMSGSIZE);
        }
        Endpoint::reply(reply_token, bytes, caps)
    }

    pub fn reply_status(reply_token: u64, op: u16, status: i64) -> IpcResult<()> {
        let hdr = MsgHeader::new(op, status);
        Self::reply_pod(reply_token, &hdr, &[])
    }
}
