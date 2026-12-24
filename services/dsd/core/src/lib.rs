// SPDX-License-Identifier: LicenseRef-Custom
// Copyright (c) 2026 Qtoom & Ameen. All rights reserved.

//! # dsd_core — النواة المنطقية الخالصة للموزّع الديناميكي للخدمات (`Dynamic Service Dispatch`)
//!
//! حزمة `no_std` خالصة (`0 unsafe`, `0 syscalls`):
//! - [`topic`]: التحقق من أسماء المواضيع الهرمية ومطابقة الأنماط (`*` و`#`).
//! - [`acl`]: بوابة صلاحيات النشر والاشتراك والأنفاق استناداً لشارة النواة (`badge`).
//! - [`graph`]: الرسم البياني الحي للخدمات وأجيال التشغيل (`epoch`) والواجهات.
//! - [`broker`]: حافلة المواضيع، الذاكرة المحتفظة (`Retained`)، طوابير الضغط الخلفي، وحواجز `DSD_OP_AWAIT`.
//! - [`lane_mgr`]: إدارة دورة حياة أنفاق الذاكرة المشتركة المباشرة (`DirectLane`).

#![no_std]

extern crate alloc;

pub mod acl;
pub mod broker;
pub mod graph;
pub mod lane_mgr;
pub mod topic;

pub use broker::{AwaitBarrier, BrokerEngine, SessionDisconnectOutcome};
pub use graph::{GraphEngine, NodeInfo, RegisterNodeReq};
pub use lane_mgr::{LaneMgr, LaneOpenReq, LaneSpec, LaneState};
