// SPDX-License-Identifier: LicenseRef-Custom
// Copyright (c) 2026 Qtoom & Ameen. All rights reserved.

//! طبقة استدعاءات النظام الخام وفك رموز الأخطاء (`qet4_abi`).

use qet4_abi::errno;

pub type SysResult<T> = core::result::Result<T, i64>;

/// تحويل عائد نداء النظام إلى `Result<u64, i64>` وفق الترميز السالب القياسي ذو 64 بت.
#[inline(always)]
pub fn decode_u64(raw: u64) -> SysResult<u64> {
    match errno::decode(raw) {
        Some(code) => Err(code),
        None => Ok(raw),
    }
}

/// تحويل عائد نداء النظام إلى `Result<(), i64>` للنداءات التي تُعيد `0` عند النجاح.
#[inline(always)]
pub fn decode_unit(raw: u64) -> SysResult<()> {
    if let Some(code) = errno::decode(raw) {
        Err(code)
    } else if raw != 0 {
        Err(errno::EPERM)
    } else {
        Ok(())
    }
}

#[cfg(target_arch = "x86_64")]
#[inline(always)]
pub unsafe fn syscall6(
    num: u64,
    a1: u64,
    a2: u64,
    a3: u64,
    a4: u64,
    a5: u64,
    a6: u64,
) -> u64 {
    let ret: u64;
    // SAFETY: Caller upholds the Qet4 x86_64 `syscall` register ABI (`rax, rdi, rsi, rdx, r10, r8, r9`).
    unsafe {
        core::arch::asm!(
            "syscall",
            inlateout("rax") num => ret,
            in("rdi") a1,
            in("rsi") a2,
            in("rdx") a3,
            in("r10") a4,
            inlateout("r8") a5 => _,
            inlateout("r9") a6 => _,
            out("rcx") _,
            out("r11") _,
            options(nostack),
        );
    }
    ret
}

#[cfg(not(target_arch = "x86_64"))]
#[inline(always)]
pub unsafe fn syscall6(
    _num: u64,
    _a1: u64,
    _a2: u64,
    _a3: u64,
    _a4: u64,
    _a5: u64,
    _a6: u64,
) -> u64 {
    errno::err(errno::ENOSYS)
}

#[inline(always)]
pub unsafe fn syscall4(num: u64, a1: u64, a2: u64, a3: u64, a4: u64) -> u64 {
    // SAFETY: Delegating 4-arg syscall with zeroed `a5/a6` to `syscall6`.
    unsafe { syscall6(num, a1, a2, a3, a4, 0, 0) }
}

#[inline(always)]
pub unsafe fn syscall2(num: u64, a1: u64, a2: u64) -> u64 {
    // SAFETY: Delegating 2-arg syscall to `syscall6`.
    unsafe { syscall6(num, a1, a2, 0, 0, 0, 0) }
}

#[inline(always)]
pub unsafe fn syscall1(num: u64, a1: u64) -> u64 {
    // SAFETY: Delegating 1-arg syscall to `syscall6`.
    unsafe { syscall6(num, a1, 0, 0, 0, 0, 0) }
}

#[inline(always)]
pub unsafe fn syscall0(num: u64) -> u64 {
    // SAFETY: Delegating 0-arg syscall to `syscall6`.
    unsafe { syscall6(num, 0, 0, 0, 0, 0, 0) }
}
