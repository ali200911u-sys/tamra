// SPDX-License-Identifier: LicenseRef-Custom
// Copyright (c) 2026 Qtoom & Ameen. All rights reserved.

//! واجهات الأجهزة، `PCI/PCIe`، `DMA`، ومنافذ الإدخال/الإخراج لمشغلات تمرة.

use qet4_abi::syscall::{
    SYS_CAP_GRANT, SYS_CAP_REVOKE, SYS_DEV_MAP, SYS_DEVICE_MAP_MMIO, SYS_DEVICE_UNMAP_MMIO,
    SYS_DMA_ALLOC, SYS_DMA_FREE, SYS_IOPORT_IN8, SYS_IOPORT_OUT8, SYS_IRQ_ACK, SYS_PCI_CFG_CTRL,
    SYS_PCI_CONFIG_READ, SYS_PCI_ENUM, UserPciDeviceInfo,
};

use crate::syscall::{decode_u64, decode_unit, syscall1, syscall2, syscall4, SysResult};

pub fn pci_count() -> SysResult<usize> {
    // SAFETY: Querying PCI device count (`out_info_ptr == 0`) via `SYS_PCI_ENUM`.
    let n = decode_u64(unsafe { syscall2(SYS_PCI_ENUM, 0, 0) })?;
    Ok(n as usize)
}

pub fn pci_get_device(idx: usize) -> SysResult<UserPciDeviceInfo> {
    let mut info = UserPciDeviceInfo::zeroed();
    // SAFETY: `info` is stack-local writable `UserPciDeviceInfo` for `SYS_PCI_ENUM`.
    decode_unit(unsafe {
        syscall2(
            SYS_PCI_ENUM,
            idx as u64,
            (&mut info as *mut UserPciDeviceInfo) as u64,
        )
    })?;
    Ok(info)
}

#[inline]
pub const fn pack_bdf(bus: u8, dev: u8, func: u8) -> u64 {
    ((bus as u64) << 16) | ((dev as u64) << 8) | (func as u64)
}

pub fn pci_cfg_ctrl(bus: u8, dev: u8, func: u8, op: u64, arg: u64) -> SysResult<u64> {
    // SAFETY: Invoking privileged `SYS_PCI_CFG_CTRL` checked by kernel `DeviceMap` caps.
    decode_u64(unsafe { syscall4(SYS_PCI_CFG_CTRL, pack_bdf(bus, dev, func), op, arg, 0) })
}

pub fn pci_config_read32(bus: u8, dev: u8, func: u8, offset: u16) -> SysResult<u32> {
    let packed = ((bus as u64) << 21) | ((dev as u64) << 16) | ((func as u64) << 8);
    // SAFETY: Reading aligned PCI config dword via `SYS_PCI_CONFIG_READ`.
    let val = decode_u64(unsafe { syscall2(SYS_PCI_CONFIG_READ, packed, offset as u64) })?;
    Ok(val as u32)
}

/// ربط ذاكرة عتاد أو مخزن الإطارات (`Framebuffer` بنمط `Write-Combining`) عبر `SYS_DEV_MAP`.
pub fn dev_map(phys_addr: u64, size_bytes: usize, virt_hint: u64) -> SysResult<u64> {
    // SAFETY: Mapping kernel-verified `DeviceMap` physical range into caller's ASpace.
    decode_u64(unsafe { syscall4(SYS_DEV_MAP, phys_addr, size_bytes as u64, virt_hint, 0) })
}

pub fn device_map_mmio(bar_phys: u64, size_bytes: usize, virt_hint: u64) -> SysResult<u64> {
    // SAFETY: Mapping kernel-verified `DeviceMap` MMIO BAR into caller's ASpace.
    decode_u64(unsafe { syscall4(SYS_DEVICE_MAP_MMIO, bar_phys, size_bytes as u64, virt_hint, 0) })
}

pub fn device_unmap_mmio(virt_base: u64, size_bytes: usize) -> SysResult<()> {
    // SAFETY: Unmapping caller MMIO window `[virt_base..virt_base+size_bytes)`.
    decode_unit(unsafe { syscall2(SYS_DEVICE_UNMAP_MMIO, virt_base, size_bytes as u64) })
}

pub fn dma_alloc(pages: usize) -> SysResult<(u64, u64)> {
    let mut phys_out: u64 = 0;
    // SAFETY: Allocating physically contiguous DMA buffer; kernel writes `phys_out`.
    let virt = decode_u64(unsafe {
        syscall2(
            SYS_DMA_ALLOC,
            pages as u64,
            (&mut phys_out as *mut u64) as u64,
        )
    })?;
    Ok((virt, phys_out))
}

pub fn dma_free(virt_addr: u64, pages: usize) -> SysResult<()> {
    // SAFETY: Unpinning and freeing DMA buffer `[virt_addr..+pages*4KB)`.
    decode_unit(unsafe { syscall2(SYS_DMA_FREE, virt_addr, pages as u64) })
}

pub fn ioport_in8(port: u16) -> SysResult<u8> {
    // SAFETY: Invoking capability-checked `SYS_IOPORT_IN8`.
    let v = decode_u64(unsafe { syscall2(SYS_IOPORT_IN8, port as u64, 0) })?;
    Ok(v as u8)
}

pub fn ioport_out8(port: u16, val: u8) -> SysResult<()> {
    // SAFETY: Invoking capability-checked `SYS_IOPORT_OUT8`.
    decode_unit(unsafe { syscall2(SYS_IOPORT_OUT8, port as u64, val as u64) })
}

pub fn irq_ack(irq: u64) -> SysResult<()> {
    // SAFETY: Invoking capability-checked `SYS_IRQ_ACK(irq)`.
    decode_unit(unsafe { syscall1(SYS_IRQ_ACK, irq) })
}

/// تفويض قدرة تقليدية/عتادية (`Spawn`, `Irq`, `Io`, `DeviceMap`, `Untyped`, إلخ) إلى عملية أخرى.
pub fn cap_grant(target_pid: u64, cap_type: u64, target_val: u64, rights: u8) -> SysResult<()> {
    // SAFETY: Invoking `SYS_CAP_GRANT(target_pid, cap_type, target_val, rights)`.
    decode_unit(unsafe {
        syscall4(
            SYS_CAP_GRANT,
            target_pid,
            cap_type,
            target_val,
            rights as u64,
        )
    })
}

pub fn cap_revoke(target_pid: u64, cap_type: u64, target_val: u64) -> SysResult<()> {
    // SAFETY: Invoking `SYS_CAP_REVOKE(target_pid, cap_type, target_val)`.
    decode_unit(unsafe { syscall4(SYS_CAP_REVOKE, target_pid, cap_type, target_val, 0) })
}
