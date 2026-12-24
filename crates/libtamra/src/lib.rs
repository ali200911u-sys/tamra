// SPDX-License-Identifier: LicenseRef-Custom
// Copyright (c) 2026 Qtoom & Ameen. All rights reserved.

//! # libtamra — مكتبة وقت التشغيل والنظام لفضاء مستخدم نظام «تمرة»
//!
//! توفر:
//! - طبقة نداءات النظام الكاملة لـ [`qet4_abi`] (`syscalls 0..=84`)
//! - مخصّص الذاكرة الديناميكي العالمي (`alloc`: `Vec`, `String`, `Box`, `BTreeMap`)
//! - مغلّفات آمنة لكائنات `EndpointObj` و`Waitset` و`ShmHandle` و`Futex PI`
//! - قارئ `Q4RD`، أدوات `PCI`/`DMA`/`IOPort`، وترويسة الإقلاع للمهام والخدمات

#![no_std]

extern crate alloc;

pub use qet4_abi as abi;
pub use tamra_proto as proto;

pub mod boot;
pub mod dev;
pub mod io;
pub mod ipc;
pub mod mem;
pub mod rt;
pub mod sync;
pub mod syscall;
pub mod waitset;

/// تعريف نقطة الدخول للمهمة الجذرية الأولى (`init`).
#[macro_export]
macro_rules! root_entry {
    ($fn_name:ident) => {
        #[unsafe(no_mangle)]
        pub extern "C" fn _start() -> ! {
            $crate::rt::run_root($fn_name)
        }
    };
}

/// تعريف نقطة الدخول لأي خدمة أو تطبيق يولد عبر `init` ويستقبل `BootHandshake`.
#[macro_export]
macro_rules! service_entry {
    ($fn_name:ident) => {
        #[unsafe(no_mangle)]
        pub extern "C" fn _start() -> ! {
            $crate::rt::run_service($fn_name)
        }
    };
}
