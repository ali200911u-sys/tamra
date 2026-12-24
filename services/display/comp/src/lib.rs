// SPDX-License-Identifier: LicenseRef-Custom
// Copyright (c) 2026 Qtoom & Ameen. All rights reserved.

//! # display_comp — مركّب العرض وإدارة الأسطح النقي لنظام «تمرة»
//!
//! حزمة `no_std` خالصة (`0 unsafe`, `0 syscalls`).

#![no_std]

pub mod compositor;
pub mod surface;

pub use compositor::{Compositor, TOP_BAR_H};
pub use surface::{MAX_SURFACE_DIM, MAX_SURFACES_PER_CLIENT, MAX_TOTAL_SURFACES, Surface};

#[cfg(test)]
mod tests {
    extern crate alloc;
    use super::*;
    use alloc::vec;
    use display_fb::Backbuffer;
    use qet4_abi::errno;
    use tamra_proto::display::{SURFACE_FLAG_DECORATED, SURFACE_FLAG_RAISE, SURFACE_FLAG_VISIBLE};

    #[test]
    fn surface_isolation_zorder_and_compositing() {
        let mut comp = Compositor::new(400, 300);
        let mut bb = Backbuffer::new(400, 300).unwrap();

        let s1 = comp
            .create_surface(101, 40, 60, 50, 40, SURFACE_FLAG_VISIBLE | SURFACE_FLAG_DECORATED)
            .unwrap();
        let s2 = comp
            .create_surface(102, 55, 75, 50, 40, SURFACE_FLAG_VISIBLE)
            .unwrap();

        // Wrong owner badge must be denied EACCES.
        assert_eq!(comp.commit_rect(101, s2, 0, 0, 10, 10), Err(errno::EACCES));
        assert_eq!(comp.destroy_surface(101, s2).unwrap_err(), errno::EACCES);

        let px1 = vec![0xFF_AA_00_00u32; 50 * 40];
        let px2 = vec![0xFF_00_BB_00u32; 50 * 40];

        let dirty = comp
            .compose(&mut bb, |id| match id {
                x if x == s1 => Some(&px1),
                x if x == s2 => Some(&px2),
                _ => None,
            })
            .unwrap();
        assert_eq!(dirty.w, 400);
        // Overlap pixel `(60, 80)` belongs to `s2` (higher Z).
        assert_eq!(bb.pixels()[80 * 400 + 60], 0xFF_00_BB_00);

        // Raise s1 to top and confirm pixel at `(60, 80)` switches to s1's color.
        comp.set_props(101, s1, 40, 60, SURFACE_FLAG_VISIBLE | SURFACE_FLAG_DECORATED | SURFACE_FLAG_RAISE)
            .unwrap();
        let _ = comp
            .compose(&mut bb, |id| match id {
                x if x == s1 => Some(&px1),
                x if x == s2 => Some(&px2),
                _ => None,
            })
            .unwrap();
        assert_eq!(bb.pixels()[80 * 400 + 60], 0xFF_AA_00_00);

        assert!(comp.destroy_surface(102, s2).is_ok());
        assert_eq!(comp.surface_count(), 1);

        // Sleep blanks frame without dropping s1; wake restores s1 intact.
        comp.set_sleeping(true);
        assert!(comp.is_sleeping());
        let _ = comp
            .compose(&mut bb, |id| if id == s1 { Some(&px1) } else { None })
            .unwrap();
        assert_eq!(bb.pixels()[80 * 400 + 60], 0xFF_02_06_17);

        comp.set_sleeping(false);
        assert!(!comp.is_sleeping());
        let _ = comp
            .compose(&mut bb, |id| if id == s1 { Some(&px1) } else { None })
            .unwrap();
        assert_eq!(bb.pixels()[80 * 400 + 60], 0xFF_AA_00_00);
    }
}
