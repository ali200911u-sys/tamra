// SPDX-License-Identifier: LicenseRef-Custom
// Copyright (c) 2026 Qtoom & Ameen. All rights reserved.

//! عميل ديناميكي ذاتي الالتحام (`DynamicClient`): يتتبع الجيل (`Epoch`) ويعيد الربط عند `-EPIPE`.

use libtamra::ipc::RecvMeta;
use qet4_abi::errno;
use tamra_proto::dsd::MAX_DSD_IFACE;
use tamra_proto::{MAX_SERVICE_NAME, ServiceTelemetryMsg};

use crate::client::{RegistryClient, ServiceClient};
use crate::codec::IpcResult;
use crate::dsd::DsdClient;

/// عميل خدمة مرن يُعيد الاتصال تلقائياً عبر `init` و`dsd` عند إعادة تشغيل الخدمة المستهدفة.
pub struct DynamicClient {
    name: [u8; MAX_SERVICE_NAME],
    name_len: u8,
    iface: [u8; MAX_DSD_IFACE],
    iface_len: u8,
    client: ServiceClient,
    epoch: u32,
    rebinds: u32,
}

impl DynamicClient {
    pub fn connect(
        reg: &RegistryClient,
        dsd: Option<&DsdClient>,
        name: &[u8],
        iface: &[u8],
        timeout_ms: u64,
    ) -> IpcResult<Self> {
        if name.len() > MAX_SERVICE_NAME || iface.len() > MAX_DSD_IFACE {
            return Err(errno::EINVAL);
        }
        let mut target_name = [0u8; MAX_SERVICE_NAME];
        let mut target_len = name.len();
        if !name.is_empty() {
            target_name[..name.len()].copy_from_slice(name);
        }

        let mut epoch = 0u32;
        if let Some(d) = dsd {
            if !name.is_empty() {
                let _ = d.await_ready(&[name]);
            }
            if let Ok(info) = d.find(name, iface) {
                epoch = info.epoch;
                if target_len == 0 {
                    let found = info.name_bytes();
                    target_len = found.len();
                    target_name[..target_len].copy_from_slice(found);
                }
            }
        }
        if target_len == 0 {
            return Err(errno::ENOENT);
        }

        let client = reg.wait_connect(&target_name[..target_len], timeout_ms)?;
        let mut ibuf = [0u8; MAX_DSD_IFACE];
        ibuf[..iface.len()].copy_from_slice(iface);

        Ok(Self {
            name: target_name,
            name_len: target_len as u8,
            iface: ibuf,
            iface_len: iface.len() as u8,
            client,
            epoch,
            rebinds: 0,
        })
    }

    pub fn name_bytes(&self) -> &[u8] {
        &self.name[..self.name_len as usize]
    }

    pub fn iface_bytes(&self) -> &[u8] {
        &self.iface[..self.iface_len as usize]
    }

    pub const fn epoch(&self) -> u32 {
        self.epoch
    }

    pub const fn rebinds(&self) -> u32 {
        self.rebinds
    }

    pub const fn inner(&self) -> &ServiceClient {
        &self.client
    }

    pub fn rebind(
        &mut self,
        reg: &RegistryClient,
        dsd: Option<&DsdClient>,
        timeout_ms: u64,
    ) -> IpcResult<u32> {
        let name = &self.name[..self.name_len as usize];
        let iface = &self.iface[..self.iface_len as usize];
        if let Some(d) = dsd {
            let _ = d.await_ready(&[name]);
            if let Ok(info) = d.find(name, iface) {
                self.epoch = info.epoch;
            } else {
                self.epoch = self.epoch.saturating_add(1).max(1);
            }
        } else {
            self.epoch = self.epoch.saturating_add(1).max(1);
        }
        self.client = reg.wait_connect(name, timeout_ms)?;
        self.rebinds = self.rebinds.saturating_add(1);
        Ok(self.epoch)
    }

    /// نداء `call_pod` ذكي يعيد الاتصال تلقائياً مرة واحدة إذا انقطع النظير (`EPIPE` أو `ESRCH`) بلا قدرات منقولة.
    pub fn call_pod_auto<Req: Copy, Resp: Copy>(
        &mut self,
        reg: &RegistryClient,
        dsd: Option<&DsdClient>,
        req: &Req,
    ) -> IpcResult<(Resp, RecvMeta)> {
        match self.client.call_pod::<Req, Resp>(req, &[]) {
            Ok(v) => Ok(v),
            Err(code) if code == errno::EPIPE || code == errno::ESRCH => {
                self.rebind(reg, dsd, 3000)?;
                self.client.call_pod::<Req, Resp>(req, &[])
            }
            Err(e) => Err(e),
        }
    }

    pub fn inspect_auto(
        &mut self,
        reg: &RegistryClient,
        dsd: Option<&DsdClient>,
    ) -> IpcResult<ServiceTelemetryMsg> {
        match self.client.inspect() {
            Ok(v) => Ok(v),
            Err(code) if code == errno::EPIPE || code == errno::ESRCH => {
                self.rebind(reg, dsd, 3000)?;
                self.client.inspect()
            }
            Err(e) => Err(e),
        }
    }
}
