// SPDX-License-Identifier: LicenseRef-Custom
// Copyright (c) 2026 Qtoom & Ameen. All rights reserved.

//! طبقة الاتصال الكائنية المستقلة (`EndpointObj`) وتمرير القدرات والشارات.

use qet4_abi::errno;
use qet4_abi::syscall::{
    IPC_OP_CALL, IPC_OP_RECV, IPC_OP_REPLY, IPC_OP_REPLY_RECV, IPC_OP_SEND, MAX_IPC_CAPS,
    MAX_IPC_DATA_BYTES, SYS_CAP_CLOSE, SYS_CAP_MINT, SYS_EP_CREATE, SYS_IPC_OP, SYS_RECV,
    SYS_SEND, UserIpcMsg,
};

use crate::syscall::{decode_u64, decode_unit, syscall1, syscall2, syscall4, syscall6, SysResult};

/// اشتقاق قدرة جديدة (بالمالك الحالي `target_pid == 0` أو عملية أخرى) مع تقليص الحقوق وتعيين شارة ثابتة.
pub fn cap_mint(src_cap_slot: u64, target_pid: u64, rights: u8, badge: u64) -> SysResult<u64> {
    // SAFETY: Invoking `SYS_CAP_MINT(src_cap_slot, target_pid, rights, badge)`.
    decode_u64(unsafe { syscall4(SYS_CAP_MINT, src_cap_slot, target_pid, rights as u64, badge) })
}

/// إغلاق خانة قدرة في `CSpace` دون إبطال الأشقاء المشتقين (`SYS_CAP_CLOSE`).
pub fn cap_close(cap_slot: u64) -> SysResult<()> {
    // SAFETY: Invoking `SYS_CAP_CLOSE(cap_slot)`.
    decode_unit(unsafe { syscall1(SYS_CAP_CLOSE, cap_slot) })
}

/// بيانات وصفية مستخرجة من رسالة `EndpointObj` واردة عبر `SYS_IPC_OP`.
#[derive(Clone, Copy, Debug)]
pub struct RecvMeta {
    pub data_len: usize,
    pub caps: [u64; MAX_IPC_CAPS],
    pub cap_count: usize,
    pub badge: u64,
    pub sender_pid: u64,
    pub reply_token: u64,
}

impl RecvMeta {
    pub fn cap(&self, idx: usize) -> Option<u64> {
        if idx < self.cap_count && self.caps[idx] != u64::MAX {
            Some(self.caps[idx])
        } else {
            None
        }
    }
}

fn fill_send_msg(data: &[u8], caps: &[u64]) -> SysResult<UserIpcMsg> {
    if data.len() > MAX_IPC_DATA_BYTES || caps.len() > MAX_IPC_CAPS {
        return Err(errno::EINVAL);
    }
    let mut msg = UserIpcMsg::zeroed();
    if !data.is_empty() {
        msg.data_ptr = data.as_ptr() as u64;
        msg.data_len = data.len() as u32;
    }
    for (i, &c) in caps.iter().enumerate() {
        msg.caps[i] = c;
    }
    msg.cap_count = caps.len() as u8;
    Ok(msg)
}

fn fill_recv_msg(recv_buf: &mut [u8]) -> SysResult<UserIpcMsg> {
    if recv_buf.len() > MAX_IPC_DATA_BYTES {
        return Err(errno::EMSGSIZE);
    }
    let mut msg = UserIpcMsg::zeroed();
    if !recv_buf.is_empty() {
        msg.data_ptr = recv_buf.as_mut_ptr() as u64;
        msg.data_cap = recv_buf.len() as u32;
    }
    Ok(msg)
}

fn meta_from_msg(msg: &UserIpcMsg) -> RecvMeta {
    RecvMeta {
        data_len: msg.data_len as usize,
        caps: msg.caps,
        cap_count: (msg.cap_count as usize).min(MAX_IPC_CAPS),
        badge: msg.badge,
        sender_pid: msg.sender_pid,
        reply_token: msg.reply_token,
    }
}

/// مقبض آمن يمتلك خانة `CapType::EndpointObj` ويغلقها تلقائياً عند الخروج (`Drop`).
pub struct Endpoint {
    cap_slot: u64,
}

impl Endpoint {
    pub fn create() -> SysResult<Self> {
        // SAFETY: Invoking `SYS_EP_CREATE`.
        let cap_slot = decode_u64(unsafe { syscall1(SYS_EP_CREATE, 0) })?;
        Ok(Self { cap_slot })
    }

    pub const fn from_raw(cap_slot: u64) -> Self {
        Self { cap_slot }
    }

    pub const fn cap_slot(&self) -> u64 {
        self.cap_slot
    }

    /// تسليم ملكية المقبض الخام دون إغلاقه عند السقوط (`Drop`).
    pub fn into_raw(mut self) -> u64 {
        let s = self.cap_slot;
        self.cap_slot = u64::MAX;
        s
    }

    /// اشتقاق مقبض جديد في CSpace العملية الحالية بحقوق مقلصة وشارة.
    pub fn mint_self(&self, rights: u8, badge: u64) -> SysResult<Endpoint> {
        let slot = cap_mint(self.cap_slot, 0, rights, badge)?;
        Ok(Endpoint::from_raw(slot))
    }

    /// اشتقاق مقبض ومنحه مباشرة إلى عملية مستهدفة (`target_pid`).
    pub fn mint_to(&self, target_pid: u64, rights: u8, badge: u64) -> SysResult<u64> {
        cap_mint(self.cap_slot, target_pid, rights, badge)
    }

    pub fn send(&self, data: &[u8], caps: &[u64]) -> SysResult<()> {
        let msg = fill_send_msg(data, caps)?;
        // SAFETY: `msg` points to valid user data/cap descriptors during synchronous `SYS_IPC_OP`.
        let raw = unsafe {
            syscall6(
                SYS_IPC_OP,
                IPC_OP_SEND,
                self.cap_slot,
                (&msg as *const UserIpcMsg) as u64,
                0,
                0,
                0,
            )
        };
        decode_unit(raw)
    }

    pub fn recv(&self, recv_buf: &mut [u8], timeout_ns: u64) -> SysResult<RecvMeta> {
        let mut msg = fill_recv_msg(recv_buf)?;
        // SAFETY: `msg` describes valid writable user buffer `[data_ptr..data_cap)` during `SYS_IPC_OP`.
        let raw = unsafe {
            syscall6(
                SYS_IPC_OP,
                IPC_OP_RECV,
                self.cap_slot,
                (&mut msg as *mut UserIpcMsg) as u64,
                0,
                timeout_ns,
                0,
            )
        };
        decode_unit(raw)?;
        Ok(meta_from_msg(&msg))
    }

    /// قراءة رسالة جاهزة فوراً دون حجب (`ETIMEDOUT` إذا كان الطابور فارغاً).
    pub fn try_recv(&self, recv_buf: &mut [u8]) -> SysResult<RecvMeta> {
        self.recv(recv_buf, 1)
    }

    pub fn call(&self, req_data: &[u8], req_caps: &[u64], resp_buf: &mut [u8]) -> SysResult<RecvMeta> {
        let send_msg = fill_send_msg(req_data, req_caps)?;
        let mut recv_msg = fill_recv_msg(resp_buf)?;
        // SAFETY: Both `send_msg` and `recv_msg` point to valid user stack structs/buffers.
        let raw = unsafe {
            syscall6(
                SYS_IPC_OP,
                IPC_OP_CALL,
                self.cap_slot,
                (&send_msg as *const UserIpcMsg) as u64,
                (&mut recv_msg as *mut UserIpcMsg) as u64,
                0,
                0,
            )
        };
        decode_unit(raw)?;
        Ok(meta_from_msg(&recv_msg))
    }

    pub fn reply(reply_token: u64, data: &[u8], caps: &[u64]) -> SysResult<()> {
        if reply_token == 0 {
            return Err(errno::EINVAL);
        }
        let mut msg = fill_send_msg(data, caps)?;
        msg.reply_token = reply_token;
        // SAFETY: Replying to valid kernel reply token via `SYS_IPC_OP`.
        let raw = unsafe {
            syscall6(
                SYS_IPC_OP,
                IPC_OP_REPLY,
                0,
                (&msg as *const UserIpcMsg) as u64,
                0,
                0,
                0,
            )
        };
        decode_unit(raw)
    }

    pub fn reply_recv(
        &self,
        reply_token: u64,
        rep_data: &[u8],
        rep_caps: &[u64],
        recv_buf: &mut [u8],
        timeout_ns: u64,
    ) -> SysResult<RecvMeta> {
        let mut rep_msg = fill_send_msg(rep_data, rep_caps)?;
        rep_msg.reply_token = reply_token;
        let mut recv_msg = fill_recv_msg(recv_buf)?;
        // SAFETY: Sending reply (when token != 0) and receiving next request cleanly into `recv_buf`.
        let raw = unsafe {
            syscall6(
                SYS_IPC_OP,
                IPC_OP_REPLY_RECV,
                self.cap_slot,
                (&rep_msg as *const UserIpcMsg) as u64,
                (&mut recv_msg as *mut UserIpcMsg) as u64,
                timeout_ns,
                0,
            )
        };
        decode_unit(raw)?;
        Ok(meta_from_msg(&recv_msg))
    }
}

impl Drop for Endpoint {
    fn drop(&mut self) {
        if self.cap_slot != u64::MAX {
            let _ = cap_close(self.cap_slot);
            self.cap_slot = u64::MAX;
        }
    }
}

/// إرسال رسالة تمهيد عبر صندوق البريد التقليدي لـ `SYS_SPAWN` (تُستخدم فقط لمصافحة الإقلاع الأولى).
pub fn legacy_send(port_idx: u64, bytes: &[u8]) -> SysResult<()> {
    // SAFETY: Valid user slice passed to kernel mailbox `SYS_SEND`.
    let raw = unsafe {
        syscall4(
            SYS_SEND,
            port_idx,
            bytes.as_ptr() as u64,
            bytes.len() as u64,
            0,
        )
    };
    decode_unit(raw)
}

/// استقبال رسالة عبر صندوق البريد الخاص بالعملية الحالية (للمصافحة الأولى في الخدمات المولودة).
pub fn legacy_recv(buf: &mut [u8]) -> SysResult<usize> {
    // SAFETY: Writable user slice passed to `SYS_RECV`.
    let n = decode_u64(unsafe { syscall2(SYS_RECV, buf.as_mut_ptr() as u64, buf.len() as u64) })?;
    Ok(n as usize)
}
