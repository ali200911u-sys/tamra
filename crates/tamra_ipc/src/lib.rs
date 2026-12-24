// SPDX-License-Identifier: LicenseRef-Custom
// Copyright (c) 2026 Qtoom & Ameen. All rights reserved.

//! # tamra_ipc — وحدة التواصل بين خدمات نظام «تمرة»
//!
//! تجمع بين:
//! - [`codec`]: ترميز وفك ترويسات `tamra_proto` والتحقق من `IPC_MSG_MAGIC` والحالة.
//! - [`client`]: [`ServiceClient`] و[`RegistryClient`] (اكتشاف الخدمات، الاتصال، الإدارة).
//! - [`server`]: [`ServiceServer`] (تسجيل تلقائي + إعلان جاهزية + حلقة `Waitset` + إغلاق مشرف موثوق).

#![no_std]

extern crate alloc;

pub mod codec;

#[cfg(target_os = "none")]
pub mod client;
#[cfg(target_os = "none")]
pub mod dsd;
#[cfg(target_os = "none")]
pub mod dynamic;
#[cfg(target_os = "none")]
pub mod lane;
#[cfg(target_os = "none")]
pub mod server;

#[cfg(target_os = "none")]
pub use client::{RegistryClient, ServiceClient};
#[cfg(target_os = "none")]
pub use dsd::DsdClient;
#[cfg(target_os = "none")]
pub use dynamic::DynamicClient;
#[cfg(target_os = "none")]
pub use lane::DirectLane;
#[cfg(target_os = "none")]
pub use libtamra::ipc::{Endpoint, RecvMeta};
#[cfg(target_os = "none")]
pub use server::{ServerEvent, ServiceServer};
