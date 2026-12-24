// SPDX-License-Identifier: LicenseRef-Custom
// Copyright (c) 2026 Qtoom & Ameen. All rights reserved.

//! وحدة تفويض الصلاحيات الدقيقة (`Zero Wildcard Caps`) عند إطلاق الخدمات من `init`.

use libtamra::boot::fb_info;
use libtamra::dev::{cap_grant, pci_count, pci_get_device};
use qet4_abi::syscall::{CAP_READ, CAP_TYPE_DEVICE_MAP, CAP_TYPE_IO, CAP_TYPE_IRQ, CAP_WRITE};
use tamra_proto::{
    BOOT_FLAG_ADMIN, BOOT_FLAG_FB_CAP, BOOT_FLAG_KBD_CAP, BOOT_FLAG_LOG_IO, BOOT_FLAG_MOUSE_CAP,
    BOOT_FLAG_PCI_CAPS, BOOT_FLAG_SHM_RO,
};

/// منح الصلاحيات الانتقائية الفعلية حسب قناع الإمكانات المطلوب وإرجاع القناع الفعلي الممنوح.
pub fn grant_service_caps(pid: u64, requested_flags: u64) -> u64 {
    let mut granted = 0u64;

    if (requested_flags & BOOT_FLAG_LOG_IO) != 0
        && cap_grant(pid, CAP_TYPE_IO, 0, CAP_WRITE).is_ok()
    {
        granted |= BOOT_FLAG_LOG_IO;
    }

    if (requested_flags & BOOT_FLAG_FB_CAP) != 0 {
        if let Ok(fb) = fb_info() {
            let fb_phys = fb.phys_addr() & !0xFFFu64;
            if fb_phys != 0
                && cap_grant(pid, CAP_TYPE_DEVICE_MAP, fb_phys, CAP_READ | CAP_WRITE).is_ok()
            {
                granted |= BOOT_FLAG_FB_CAP;
            }
        }
    }

    if (requested_flags & BOOT_FLAG_KBD_CAP) != 0
        && cap_grant(pid, CAP_TYPE_IO, 0x60, CAP_READ | CAP_WRITE).is_ok()
        && cap_grant(pid, CAP_TYPE_IRQ, 1, CAP_READ | CAP_WRITE).is_ok()
    {
        granted |= BOOT_FLAG_KBD_CAP;
    }

    if (requested_flags & BOOT_FLAG_MOUSE_CAP) != 0
        && cap_grant(pid, CAP_TYPE_IO, 0x60, CAP_READ | CAP_WRITE).is_ok()
        && cap_grant(pid, CAP_TYPE_IRQ, 12, CAP_READ | CAP_WRITE).is_ok()
    {
        granted |= BOOT_FLAG_MOUSE_CAP;
    }

    if (requested_flags & BOOT_FLAG_PCI_CAPS) != 0 && grant_pci_storage_caps(pid) {
        granted |= BOOT_FLAG_PCI_CAPS;
    }

    if (requested_flags & BOOT_FLAG_SHM_RO) != 0 {
        granted |= BOOT_FLAG_SHM_RO;
    }

    if (requested_flags & BOOT_FLAG_ADMIN) != 0 {
        granted |= BOOT_FLAG_ADMIN;
    }

    granted
}

fn grant_pci_storage_caps(pid: u64) -> bool {
    let Ok(count) = pci_count() else {
        return false;
    };
    let mut granted_any = false;
    for i in 0..count {
        if let Ok(dev) = pci_get_device(i) {
            if dev.class_code == 0x01 {
                for b in 0..(dev.bar_count as usize).min(6) {
                    let bar = dev.bars[b];
                    if bar.is_io == 0 && bar.base != 0 {
                        let _ = cap_grant(
                            pid,
                            CAP_TYPE_DEVICE_MAP,
                            bar.base & !0xFFFu64,
                            CAP_READ | CAP_WRITE,
                        );
                    }
                }
                if dev.irq_line != 0 && dev.irq_line != 0xFF {
                    let _ = cap_grant(pid, CAP_TYPE_IRQ, dev.irq_line as u64, CAP_READ | CAP_WRITE);
                }
                granted_any = true;
            }
        }
    }
    granted_any
}
