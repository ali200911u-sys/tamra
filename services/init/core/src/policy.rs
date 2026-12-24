// SPDX-License-Identifier: LicenseRef-Custom
// Copyright (c) 2026 Qtoom & Ameen. All rights reserved.

//! سياسات إعادة التشغيل، منع حلقات الانهيار (`Crash-Loop`)، والتحقق من صلاحية الإدارة (`ACL`).

use tamra_proto::{BOOT_FLAG_ADMIN, RestartPolicy};

/// الحد الأقصى للانهيارات المتتالية السريعة قبل تعليق الخدمة بحالة `Failed`.
pub const MAX_RAPID_CRASHES: u32 = 5;

/// نافذة القياس الزمنية لحساب الانهيارات السريعة (`10` ثوانٍ بالنانوثانية).
pub const CRASH_WINDOW_NS: u64 = 10_000_000_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RestartDecision {
    Stop,
    Restart { attempt: u32 },
    MarkFailed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CrashTracker {
    pub rapid_crashes: u32,
    pub total_restarts: u32,
    pub window_start_ns: u64,
    pub last_start_ns: u64,
}

impl CrashTracker {
    pub const fn new() -> Self {
        Self {
            rapid_crashes: 0,
            total_restarts: 0,
            window_start_ns: 0,
            last_start_ns: 0,
        }
    }

    pub fn record_start(&mut self, now_ns: u64) {
        self.last_start_ns = now_ns;
        if self.window_start_ns == 0 {
            self.window_start_ns = now_ns;
        }
    }

    pub fn reset(&mut self) {
        self.rapid_crashes = 0;
        self.window_start_ns = 0;
    }

    pub fn evaluate_exit(
        &mut self,
        policy: RestartPolicy,
        exit_code: u64,
        manual_stop: bool,
        pending_restart: bool,
        now_ns: u64,
    ) -> RestartDecision {
        if manual_stop {
            return RestartDecision::Stop;
        }

        if pending_restart {
            self.total_restarts = self.total_restarts.saturating_add(1);
            return RestartDecision::Restart {
                attempt: self.total_restarts,
            };
        }

        let want_restart = match policy {
            RestartPolicy::Never => false,
            RestartPolicy::OnFailure => exit_code != 0,
            RestartPolicy::Always => true,
        };
        if !want_restart {
            return RestartDecision::Stop;
        }

        if self.window_start_ns == 0
            || now_ns.saturating_sub(self.window_start_ns) > CRASH_WINDOW_NS
        {
            self.window_start_ns = now_ns;
            self.rapid_crashes = 1;
        } else {
            self.rapid_crashes = self.rapid_crashes.saturating_add(1);
        }

        if self.rapid_crashes > MAX_RAPID_CRASHES {
            return RestartDecision::MarkFailed;
        }

        self.total_restarts = self.total_restarts.saturating_add(1);
        RestartDecision::Restart {
            attempt: self.total_restarts,
        }
    }
}

/// هل تمتلك العملية صلاحية الإدارة (`BOOT_FLAG_ADMIN`)؟
#[inline]
pub const fn has_admin_flag(boot_flags: u64) -> bool {
    (boot_flags & BOOT_FLAG_ADMIN) != 0
}
