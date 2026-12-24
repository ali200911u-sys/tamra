// SPDX-License-Identifier: LicenseRef-Custom
// Copyright (c) 2026 Qtoom & Ameen. All rights reserved.

//! بدائيات التزامن في فضاء المستخدم فوق `Futex` النواة دون أي `static mut`.

use core::cell::UnsafeCell;
use core::ops::{Deref, DerefMut};
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use qet4_abi::errno;
use qet4_abi::syscall::{SYS_FUTEX_WAIT, SYS_FUTEX_WAKE, SYS_YIELD};

use crate::syscall::{decode_unit, syscall1, syscall4};

/// خلية قابلة للمشاركة الآمنة تُحاط بمزامنة خارجية بديلاً نظيفاً عن `static mut`.
#[repr(transparent)]
pub struct SyncCell<T>(UnsafeCell<T>);

// SAFETY: Access is serialized externally by callers using locks or once-init fences.
unsafe impl<T: Send> Sync for SyncCell<T> {}
// SAFETY: `T` is `Send`, matching `SyncCell<T>` ownership transfer semantics.
unsafe impl<T: Send> Send for SyncCell<T> {}

impl<T> SyncCell<T> {
    pub const fn new(val: T) -> Self {
        Self(UnsafeCell::new(val))
    }

    #[inline(always)]
    pub fn get(&self) -> *mut T {
        self.0.get()
    }
}

/// قفل `Futex` منخفض المستوى يدعم توريث الأولوية عبر `owner_pid_hint`.
pub struct FutexLock<T> {
    state: AtomicU32,
    owner_pid: AtomicU64,
    data: UnsafeCell<T>,
}

// SAFETY: Mutual exclusion via `FutexLock::state` guarantees serialized `&mut T` access.
unsafe impl<T: Send> Sync for FutexLock<T> {}
// SAFETY: `T: Send` allows safe transfer across threads protected by `FutexLock`.
unsafe impl<T: Send> Send for FutexLock<T> {}

impl<T> FutexLock<T> {
    pub const fn new(val: T) -> Self {
        Self {
            state: AtomicU32::new(0),
            owner_pid: AtomicU64::new(0),
            data: UnsafeCell::new(val),
        }
    }

    pub fn lock(&self) -> FutexGuard<'_, T> {
        if self
            .state
            .compare_exchange(0, 1, Ordering::Acquire, Ordering::Relaxed)
            .is_err()
        {
            self.lock_contended();
        }
        let my_pid = crate::rt::current_pid();
        self.owner_pid.store(my_pid, Ordering::Release);
        FutexGuard { lock: self }
    }

    #[cold]
    fn lock_contended(&self) {
        let mut spins = 0u32;
        loop {
            if self.state.load(Ordering::Relaxed) == 0
                && self
                    .state
                    .compare_exchange(0, 1, Ordering::Acquire, Ordering::Relaxed)
                    .is_ok()
            {
                return;
            }
            if spins < 32 {
                spins += 1;
                core::hint::spin_loop();
                continue;
            }
            let prev = self.state.swap(2, Ordering::Acquire);
            if prev == 0 {
                return;
            }
            let owner = self.owner_pid.load(Ordering::Acquire);
            let addr = (&self.state as *const AtomicU32) as u64;
            // SAFETY: `addr` points to live aligned `u32` atomic lock word in caller's ASpace.
            let raw = unsafe { syscall4(SYS_FUTEX_WAIT, addr, 2, 0, owner) };
            if let Err(code) = decode_unit(raw) {
                if code != errno::EAGAIN && code != errno::EINTR {
                    // SAFETY: Fallback yield only on transient futex table saturation (`ENOMEM`).
                    let _ = unsafe { syscall1(SYS_YIELD, 0) };
                }
            }
        }
    }
}

pub struct FutexGuard<'a, T> {
    lock: &'a FutexLock<T>,
}

impl<T> Deref for FutexGuard<'_, T> {
    type Target = T;
    fn deref(&self) -> &T {
        // SAFETY: `FutexGuard` holds exclusive lock ownership.
        unsafe { &*self.lock.data.get() }
    }
}

impl<T> DerefMut for FutexGuard<'_, T> {
    fn deref_mut(&mut self) -> &mut T {
        // SAFETY: `FutexGuard` holds exclusive lock ownership.
        unsafe { &mut *self.lock.data.get() }
    }
}

impl<T> Drop for FutexGuard<'_, T> {
    fn drop(&mut self) {
        self.lock.owner_pid.store(0, Ordering::Release);
        if self.lock.state.swap(0, Ordering::Release) == 2 {
            let addr = (&self.lock.state as *const AtomicU32) as u64;
            // SAFETY: Waking one futex waiter on valid lock word address `addr`.
            let _ = unsafe { syscall4(SYS_FUTEX_WAKE, addr, 1, 0, 0) };
        }
    }
}
