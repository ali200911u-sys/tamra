// SPDX-License-Identifier: LicenseRef-Custom
// Copyright (c) 2026 Qtoom & Ameen. All rights reserved.

//! طبقة الإخراج التسلسلي والتنسيق الذري (`SYS_WRITE` -> COM1 Serial).

use core::fmt;
use qet4_abi::syscall::SYS_WRITE;

use crate::sync::FutexLock;
use crate::syscall::{decode_unit, syscall2, SysResult};

static LOG_LOCK: FutexLock<()> = FutexLock::new(());

/// إرسال شريحة بايتات مباشرة إلى السيريال (`COM1`) إن امتلكت المهمة قدرة `Io(0)`.
pub fn write_serial(bytes: &[u8]) -> SysResult<()> {
    let mut off = 0usize;
    while off < bytes.len() {
        let chunk = (bytes.len() - off).min(4096);
        let ptr = bytes[off..].as_ptr() as u64;
        // SAFETY: `ptr` points to readable slice `[off..off+chunk)` in current user space.
        decode_unit(unsafe { syscall2(SYS_WRITE, ptr, chunk as u64) })?;
        off += chunk;
    }
    Ok(())
}

struct LineBuf {
    buf: [u8; 512],
    len: usize,
}

impl LineBuf {
    const fn new() -> Self {
        Self {
            buf: [0u8; 512],
            len: 0,
        }
    }

    fn flush(&mut self) {
        if self.len > 0 {
            let _ = write_serial(&self.buf[..self.len]);
            self.len = 0;
        }
    }
}

impl fmt::Write for LineBuf {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        let mut bytes = s.as_bytes();
        while !bytes.is_empty() {
            let avail = self.buf.len() - self.len;
            if avail == 0 {
                self.flush();
                continue;
            }
            let take = bytes.len().min(avail);
            self.buf[self.len..self.len + take].copy_from_slice(&bytes[..take]);
            self.len += take;
            bytes = &bytes[take..];
        }
        Ok(())
    }
}

/// طباعة سطر منسّق في نداء `SYS_WRITE` ذري واحد (يمنع تداخل المخرجات بين المعالجات).
pub fn log_fmt(args: fmt::Arguments<'_>) {
    let _guard = LOG_LOCK.lock();
    let mut line = LineBuf::new();
    let _ = fmt::write(&mut line, args);
    line.flush();
}

/// طباعة سلسلة منسّقة دون قفل — مخصّصة لمسار `panic` فقط.
pub fn log_fmt_unlocked(args: fmt::Arguments<'_>) {
    let mut line = LineBuf::new();
    let _ = fmt::write(&mut line, args);
    line.flush();
}

#[macro_export]
macro_rules! tprint {
    ($($arg:tt)*) => {
        $crate::io::log_fmt(core::format_args!($($arg)*))
    };
}

#[macro_export]
macro_rules! tprintln {
    () => {
        $crate::io::log_fmt(core::format_args!("\n"))
    };
    ($($arg:tt)*) => {
        $crate::io::log_fmt(core::format_args!("{}\n", core::format_args!($($arg)*)))
    };
}
