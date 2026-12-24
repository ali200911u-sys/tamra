// SPDX-License-Identifier: LicenseRef-Custom
// Copyright (c) 2026 Qtoom & Ameen. All rights reserved.

//! # init_core — محرك السياسات وإدارة الخدمات النقي لـ `init (PID 1)`
//!
//! حزمة `no_std` خالية تماماً من `unsafe` ونداءات النظام، تُمكّن اختبار
//! مسجل الخدمات، صلاحيات الإدارة (`ACL`)، وحماية حلقات الانهيار (`Crash-Loop`) على Linux مباشرةً.

#![no_std]

extern crate alloc;

pub mod policy;
pub mod registry;
pub mod supervisor;

pub use policy::{CRASH_WINDOW_NS, MAX_RAPID_CRASHES};
pub use supervisor::{
    ExitOutcome, LookupOutcome, ManagedService, ServiceSpec, SupervisorAction, SupervisorCore,
};

#[cfg(test)]
mod tests {
    use super::*;
    use qet4_abi::errno;
    use tamra_proto::{
        ActivationMode, BADGE_ADMIN_PREFIX, BADGE_CLIENT_PREFIX, BOOT_FLAG_ADMIN,
        BOOT_FLAG_LOG_IO, REG_OP_RESTART, REG_OP_START, REG_OP_STOP, RegistryNameMsg,
        RestartPolicy, ServiceKind, ServiceState,
    };

    #[test]
    fn lifecycle_auto_restart_and_crash_loop_guard() {
        let mut core = SupervisorCore::new();
        let idx = core
            .add_service(b"display", ServiceKind::Display, BOOT_FLAG_LOG_IO, RestartPolicy::OnFailure)
            .unwrap();
        let actions = core.prepare_boot_spawns(1_000_000);
        assert_eq!(actions.len(), 1);
        core.mark_spawned(idx, 10);

        // First 5 rapid crashes trigger restart attempts 1..=5.
        for attempt in 1..=MAX_RAPID_CRASHES {
            let pid = 9 + attempt as u64;
            let t = 1_000_000 + (attempt as u64) * 100_000;
            let (acts, out) = core.on_process_exit(pid, 1, t);
            let out = out.unwrap();
            assert_eq!(out.new_state, ServiceState::Starting);
            assert_eq!(out.attempt, attempt);
            assert!(matches!(
                acts.as_slice(),
                [SupervisorAction::SpawnService { attempt: a, .. }] if *a == attempt
            ));
            core.mark_spawned(idx, pid + 1);
        }

        // 6th rapid crash within CRASH_WINDOW_NS halts in Failed state.
        let (acts, out) = core.on_process_exit(15, 1, 2_000_000);
        let out = out.unwrap();
        assert_eq!(out.new_state, ServiceState::Failed);
        assert!(acts.is_empty());
    }

    #[test]
    fn acl_rejects_unprivileged_stop_and_allows_admin_stop_restart() {
        let mut core = SupervisorCore::new();
        let disp = core
            .add_service(b"display", ServiceKind::Display, BOOT_FLAG_LOG_IO, RestartPolicy::Always)
            .unwrap();
        let _probe = core
            .add_service(b"sys_probe", ServiceKind::Probe, BOOT_FLAG_LOG_IO, RestartPolicy::Never)
            .unwrap();
        let _admin = core
            .add_service(b"shell", ServiceKind::App, BOOT_FLAG_LOG_IO | BOOT_FLAG_ADMIN, RestartPolicy::Never)
            .unwrap();
        let _ = core.prepare_boot_spawns(1_000);
        core.mark_spawned(disp, 2);
        core.mark_spawned(1, 3);
        core.mark_spawned(2, 4);

        let reg_req = RegistryNameMsg::new(2, ServiceKind::Display, b"display").unwrap();
        let (rep, err_cap) = core.handle_register(100, 2, &reg_req, Some(20));
        assert_eq!(rep.hdr.status, 0);
        assert!(err_cap.is_none());
        let rdy = core.handle_ready(2, &reg_req);
        assert_eq!(rdy.hdr.status, 0);

        // Non-admin badge (101 = probe) must be denied STOP with EACCES.
        let stop_req = RegistryNameMsg::new(REG_OP_STOP, ServiceKind::App, b"display").unwrap();
        let err = core.handle_control(101, REG_OP_STOP, &stop_req, 5_000).unwrap_err();
        assert_eq!(err.hdr.status, errno::EACCES);

        // Admin badge (102 = shell) gets SendShutdown action and manual stop prevents Always restart.
        let (acts, rep) = core.handle_control(102, REG_OP_STOP, &stop_req, 6_000).unwrap();
        assert_eq!(rep.hdr.status, 0);
        assert_eq!(
            acts,
            alloc::vec![SupervisorAction::SendShutdown { ep_cap_slot: 20, pid: 2 }]
        );
        let (exit_acts, outcome) = core.on_process_exit(2, 0, 7_000);
        assert_eq!(outcome.unwrap().new_state, ServiceState::Stopped);
        assert_eq!(exit_acts, alloc::vec![SupervisorAction::CloseCap { cap_slot: 20 }]);

        // Admin can cleanly START a Stopped service again.
        let start_req = RegistryNameMsg::new(REG_OP_START, ServiceKind::App, b"display").unwrap();
        let (start_acts, _) = core.handle_control(102, REG_OP_START, &start_req, 8_000).unwrap();
        assert!(matches!(
            start_acts.as_slice(),
            [SupervisorAction::SpawnService { spec_idx: 0, .. }]
        ));
        core.mark_spawned(disp, 5);
        let (rep2, _) = core.handle_register(100, 5, &reg_req, Some(21));
        assert_eq!(rep2.hdr.status, 0);

        // Admin RESTART triggers SendShutdown, then on_process_exit respawns immediately.
        let rst_req = RegistryNameMsg::new(REG_OP_RESTART, ServiceKind::App, b"display").unwrap();
        let (rst_acts, _) = core.handle_control(102, REG_OP_RESTART, &rst_req, 9_000).unwrap();
        assert_eq!(
            rst_acts,
            alloc::vec![SupervisorAction::SendShutdown { ep_cap_slot: 21, pid: 5 }]
        );
        let (respawn_acts, outcome2) = core.on_process_exit(5, 0, 10_000);
        assert_eq!(outcome2.unwrap().new_state, ServiceState::Starting);
        assert_eq!(core.count_published(), 0);
        assert_eq!(respawn_acts.len(), 2);

        // Check client vs admin lookup badge prefix.
        let (rep3, _) = core.handle_register(100, 6, &reg_req, Some(22));
        assert_eq!(rep3.hdr.status, 0);
        let lk = RegistryNameMsg::new(3, ServiceKind::App, b"display").unwrap();
        assert_eq!(
            core.handle_lookup(101, &lk, 11_000).unwrap(),
            LookupOutcome::Found {
                cap_slot: 22,
                mint_badge: BADGE_CLIENT_PREFIX | 101,
                rep: match core.handle_lookup(101, &lk, 11_000).unwrap() {
                    LookupOutcome::Found { rep, .. } => rep,
                    _ => unreachable!(),
                }
            }
        );
        match core.handle_lookup(102, &lk, 12_000).unwrap() {
            LookupOutcome::Found { mint_badge, .. } => {
                assert_eq!(mint_badge, BADGE_ADMIN_PREFIX | 102);
            }
            _ => panic!("expected Found for admin"),
        }
    }

    #[test]
    fn on_demand_activation_and_managed_enumeration() {
        let mut core = SupervisorCore::new();
        core.add_service(b"display", ServiceKind::Display, BOOT_FLAG_LOG_IO, RestartPolicy::Always)
            .unwrap();
        let upd_idx = core
            .add_service_with_mode(
                b"updater",
                ServiceKind::Updater,
                BOOT_FLAG_LOG_IO,
                RestartPolicy::OnFailure,
                ActivationMode::OnDemand,
            )
            .unwrap();

        // Only Eager service ('display') spawns at boot.
        let boot_acts = core.prepare_boot_spawns(100);
        assert_eq!(boot_acts.len(), 1);
        assert_eq!(core.handle_managed_count().count_or_extra, 2);

        let st_upd = core.handle_managed_get(upd_idx, 200);
        assert_eq!(st_upd.state, ServiceState::Stopped as u8);
        assert_eq!(st_upd.activation_mode, ActivationMode::OnDemand as u8);

        // First lookup triggers OnDemand launch and returns EAGAIN; second while Starting returns Err(EAGAIN) without re-spawning.
        let lk = RegistryNameMsg::new(3, ServiceKind::App, b"updater").unwrap();
        match core.handle_lookup(100, &lk, 300).unwrap() {
            LookupOutcome::Activate { actions, rep } => {
                assert_eq!(rep.hdr.status, errno::EAGAIN);
                assert_eq!(actions.len(), 1);
            }
            _ => panic!("expected OnDemand activation"),
        }
        let err = core.handle_lookup(100, &lk, 350).unwrap_err();
        assert_eq!(err.hdr.status, errno::EAGAIN);

        // Once updater spawns, registers and marks ready, lookup returns Found.
        core.mark_spawned(upd_idx, 12);
        let reg = RegistryNameMsg::new(2, ServiceKind::Updater, b"updater").unwrap();
        let _ = core.handle_register(101, 12, &reg, Some(50));
        let _ = core.handle_ready(12, &reg);
        assert!(matches!(
            core.handle_lookup(100, &lk, 400).unwrap(),
            LookupOutcome::Found { cap_slot: 50, .. }
        ));
    }

    #[test]
    fn ready_rejects_impersonating_pid() {
        let mut core = SupervisorCore::new();
        let s = core
            .add_service(b"vfs", ServiceKind::Vfs, BOOT_FLAG_LOG_IO, RestartPolicy::OnFailure)
            .unwrap();
        let _ = core.prepare_boot_spawns(10);
        core.mark_spawned(s, 7);

        let reg = RegistryNameMsg::new(2, ServiceKind::Vfs, b"vfs").unwrap();
        let _ = core.handle_register(100, 7, &reg, Some(30));

        // Another PID (99) trying to mark 'vfs' ready gets EACCES.
        let err = core.handle_ready(99, &reg);
        assert_eq!(err.hdr.status, errno::EACCES);

        // Owner PID (7) succeeds.
        let ok = core.handle_ready(7, &reg);
        assert_eq!(ok.hdr.status, 0);
    }
}
