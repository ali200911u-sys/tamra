// SPDX-License-Identifier: LicenseRef-Custom
// Copyright (c) 2026 Qtoom & Ameen. All rights reserved.

//! # tamra_ring — حلقات تدفّق خالية من الأقفال للذاكرة المشتركة (`DirectLane`)
//!
//! حزمة `no_std` خالصة (`0 unsafe`, `0 syscalls`) تعمل مباشرة فوق شرائح [`AtomicU8`]
//! وعناوين خطوط الكاش المعزولة (`64 B`) لمنع *False Sharing* بين المعالجات.

#![cfg_attr(not(test), no_std)]

pub mod frame;
pub mod spsc;

pub use frame::{FRAME_ALIGN, FRAME_HDR_SIZE, RingFrameHdr};
pub use spsc::{
    ConsumerLine, ProducerLine, RING_HDR_SIZE, RING_MAGIC, RING_PAGE_DATA_BYTES, SpscPage,
    SpscRing,
};
