// SPDX-License-Identifier: LicenseRef-Custom
// Copyright (c) 2026 Qtoom & Ameen. All rights reserved.

//! أدوات ترميز وفك ترميز رسائل [`tamra_proto`] فوق [`qet4_abi::errno`].

use qet4_abi::errno;
use tamra_proto::{MsgHeader, decode_pod, encode_pod};

pub type IpcResult<T> = core::result::Result<T, i64>;

/// ترميز بنية POD في بافر والتحقق من الملاءمة.
pub fn pack_pod<T: Copy>(val: &T, buf: &mut [u8]) -> IpcResult<usize> {
    encode_pod(val, buf).ok_or(errno::EMSGSIZE)
}

/// فك ترويسة [`MsgHeader`] والتحقق من علامة السحر [`IPC_MSG_MAGIC`](tamra_proto::IPC_MSG_MAGIC).
pub fn parse_header(payload: &[u8]) -> IpcResult<MsgHeader> {
    let hdr = decode_pod::<MsgHeader>(payload).ok_or(errno::EINVAL)?;
    if !hdr.is_valid() {
        return Err(errno::EINVAL);
    }
    Ok(hdr)
}

/// فك بنية POD تضم [`MsgHeader`] والتحقق من السحر ومن حالة الرد (`hdr.status`).
pub fn unpack_reply<T: Copy>(payload: &[u8]) -> IpcResult<T> {
    let hdr = parse_header(payload)?;
    if hdr.status < 0 {
        return Err(hdr.status);
    }
    decode_pod::<T>(payload).ok_or(errno::EINVAL)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tamra_proto::{IPC_MSG_MAGIC, REG_OP_PING, RegistryReplyMsg};

    #[test]
    fn reject_invalid_magic_header() {
        let bad = [0u8; 32];
        assert_eq!(parse_header(&bad), Err(errno::EINVAL));

        let mut ok = RegistryReplyMsg::empty(REG_OP_PING, 0);
        assert_eq!(ok.hdr.magic, IPC_MSG_MAGIC);
        ok.pid = 7;
        let mut buf = [0u8; 96];
        let n = pack_pod(&ok, &mut buf).unwrap();
        let decoded: RegistryReplyMsg = unpack_reply(&buf[..n]).unwrap();
        assert_eq!(decoded.pid, 7);
    }

    #[test]
    fn propagate_negative_reply_status() {
        let err_rep = RegistryReplyMsg::empty(REG_OP_PING, errno::EACCES);
        let mut buf = [0u8; 96];
        let n = pack_pod(&err_rep, &mut buf).unwrap();
        let res: IpcResult<RegistryReplyMsg> = unpack_reply(&buf[..n]);
        assert_eq!(res, Err(errno::EACCES));
    }
}
