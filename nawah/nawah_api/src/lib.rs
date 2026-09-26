//! # Nawah API — واجهة استدعاءات نظام نواة (العقد المقدس)
//!
//! هذه المكتبة هي **الواجهة الثابتة الوحيدة** بين النواة والعالم الخارجي.
//! كل برنامج مستخدم (سائق، خدمة، تطبيق) يعتمد فقط على هذه المكتبة.
//!
//! # القاعدة الذهبية
//! **أرقام الاستدعاءات وتوقيعاتها لا تتغير أبداً.**
//! النواة حرة في تغيير كل شيء داخلها (خوارزميات، هياكل بيانات)
//! طالما تحترم هذا العقد.
//!
//! # اتفاقية الاستدعاء (Syscall ABI)
//! ```text
//! rax = رقم الاستدعاء
//! rdi = المعامل الأول (arg1)
//! rsi = المعامل الثاني (arg2)
//! rdx = المعامل الثالث (arg3)
//! r10 = المعامل الرابع (arg4) — ليس rcx لأن syscall يكتب فيه!
//!
//! القيمة المرجعة في rax
//! ```

#![no_std]

// ══════════════════════════════════════════════════════════════
//  أرقام الاستدعاءات — ثابتة للأبد
// ══════════════════════════════════════════════════════════════

/// إنهاء العملية الحالية
pub const SYS_EXIT: u64 = 0;

/// كتابة نص على الشاشة
/// - arg1: مؤشر للنص
/// - arg2: طول النص
pub const SYS_WRITE: u64 = 1;

/// إرسال رسالة عبر منفذ IPC
/// - arg1: رقم المنفذ (port_index) — ليس PID!
/// - arg2: مؤشر للرسالة
/// - arg3: طول الرسالة
pub const SYS_SEND: u64 = 2;

/// استقبال رسالة (يحظر حتى وصول رسالة)
/// - arg1: مؤشر لمخزن الاستقبال
/// - arg2: حجم المخزن
/// - يرجع: طول الرسالة الفعلي
pub const SYS_RECV: u64 = 3;

/// التنازل عن المعالج طوعياً
pub const SYS_YIELD: u64 = 4;

/// إطلاق عملية مستخدم جديدة من بيانات ELF مدمجة
/// - arg1: مؤشر لبيانات ELF
/// - arg2: حجم البيانات
/// - يرجع: PID العملية الجديدة عند النجاح
/// ⚠️  يتطلب صلاحية PID 1 (init) — أي عملية أخرى تستقبل EPERM
/// ⚠️  TODO: استبدال بـ Capability Token حقيقي في مرحلة لاحقة
pub const SYS_SPAWN: u64 = 5;

/// جلب PID آخر مرسل استُقبلت منه رسالة عبر SYS_RECV
/// - لا معاملات
/// - يرجع: PID المرسل (0 = لم تُستقبل أي رسالة بعد)
pub const SYS_GET_SENDER: u64 = 6;

/// رسم حرف واحد على VGA بموضع وألوان محددة
/// - arg1=col (0..79), arg2=row (0..24)
/// - arg3=packed: bits[7:0]=ch, bits[15:8]=(bg<<4|fg)
/// ✅ 3 معاملات فقط — لا تغيير لـ ABI أو syscall_dispatch
pub const SYS_DRAW: u64 = 7;

/// قراءة scancode من لوحة المفاتيح PS/2 — non-blocking
/// - يُعيد 0 إذا لا توجد بيانات (أو بيانات ماوس تمت فلترتها)
/// - يُعيد scancode (1..127) عند ضغطة مفتاح (make code)
/// - يُعيد scancode (128..255) عند إفلات مفتاح (break code)
pub const SYS_READ_KEY: u64 = 8;

// ══════════════════════════════════════════════════════════════
//  دوال الاستدعاء الآمنة
// ══════════════════════════════════════════════════════════════

/// تنفيذ استدعاء نظام بدون معاملات
#[inline(always)]
pub fn syscall0(num: u64) -> u64 {
    let ret: u64;
    unsafe {
        core::arch::asm!(
            "syscall",
            in("rax") num,
            lateout("rax") ret,
            lateout("rcx") _,  // syscall يدمرها
            lateout("r11") _,  // syscall يدمرها
            options(nostack),
        );
    }
    ret
}

/// تنفيذ استدعاء نظام بمعامل واحد
#[inline(always)]
pub fn syscall1(num: u64, arg1: u64) -> u64 {
    let ret: u64;
    unsafe {
        core::arch::asm!(
            "syscall",
            in("rax") num,
            in("rdi") arg1,
            lateout("rax") ret,
            lateout("rcx") _,
            lateout("r11") _,
            options(nostack),
        );
    }
    ret
}

/// تنفيذ استدعاء نظام بمعاملين
#[inline(always)]
pub fn syscall2(num: u64, arg1: u64, arg2: u64) -> u64 {
    let ret: u64;
    unsafe {
        core::arch::asm!(
            "syscall",
            in("rax") num,
            in("rdi") arg1,
            in("rsi") arg2,
            lateout("rax") ret,
            lateout("rcx") _,
            lateout("r11") _,
            options(nostack),
        );
    }
    ret
}

/// تنفيذ استدعاء نظام بثلاثة معاملات
#[inline(always)]
pub fn syscall3(num: u64, arg1: u64, arg2: u64, arg3: u64) -> u64 {
    let ret: u64;
    unsafe {
        core::arch::asm!(
            "syscall",
            in("rax") num,
            in("rdi") arg1,
            in("rsi") arg2,
            in("rdx") arg3,
            lateout("rax") ret,
            lateout("rcx") _,
            lateout("r11") _,
            options(nostack),
        );
    }
    ret
}

// ══════════════════════════════════════════════════════════════
//  واجهة عالية المستوى — يستخدمها المبرمج العادي
// ══════════════════════════════════════════════════════════════

/// إنهاء العملية
pub fn exit() -> ! {
    syscall0(SYS_EXIT);
    // لن نصل هنا أبداً — النواة تقتل العملية
    loop {}
}

/// كتابة نص على الشاشة
pub fn write(msg: &[u8]) -> u64 {
    syscall2(SYS_WRITE, msg.as_ptr() as u64, msg.len() as u64)
}

/// كتابة سلسلة نصية على الشاشة
pub fn print(s: &str) -> u64 {
    write(s.as_bytes())
}

/// إرسال رسالة عبر منفذ IPC
pub fn send(port: usize, msg: &[u8]) -> u64 {
    syscall3(SYS_SEND, port as u64, msg.as_ptr() as u64, msg.len() as u64)
}

/// استقبال رسالة (يحظر حتى الوصول)
pub fn recv(buf: &mut [u8]) -> u64 {
    syscall2(SYS_RECV, buf.as_mut_ptr() as u64, buf.len() as u64)
}

/// التنازل عن المعالج
pub fn yield_now() -> u64 {
    syscall0(SYS_YIELD)
}

/// إطلاق عملية مستخدم جديدة من بيانات ELF مدمجة
///
/// ⚠️  يتطلب صلاحية PID 1 (init) — أي عملية أخرى تستقبل EPERM (u64::MAX-2)
/// ⚠️  TODO: استبدال بـ Capability Token حقيقي في مرحلة لاحقة
///
/// - النجاح: Ok(pid) — PID العملية الجديدة
/// - الفشل:  Err(errno) — رمز الخطأ من النواة
pub fn spawn(elf_data: &[u8]) -> Result<u64, u64> {
    let ret = syscall2(SYS_SPAWN, elf_data.as_ptr() as u64, elf_data.len() as u64);
    // u64::MAX..u64::MAX-10 محجوزة لأكواد الخطأ
    if ret >= u64::MAX - 10 { Err(ret) } else { Ok(ret) }
}

/// جلب PID آخر مرسل استُقبلت منه رسالة عبر SYS_RECV
/// - يُعيد 0 إذا لم تُستقبل أي رسالة بعد
pub fn get_sender() -> u64 {
    syscall0(SYS_GET_SENDER)
}

/// تحويل u64 لسلسلة بايتات عشرية في مخزن مُعطى — بدون heap
///
/// يُعيد شريحة من `buf` تحتوي التمثيل العشري للرقم.
/// مثال: `u64_to_str(42, &mut buf)` → `b"42"`
pub fn u64_to_str<'a>(mut n: u64, buf: &'a mut [u8; 20]) -> &'a [u8] {
    if n == 0 {
        buf[0] = b'0';
        return &buf[..1];
    }
    let mut i = buf.len();
    while n > 0 && i > 0 {
        i -= 1;
        buf[i] = b'0' + (n % 10) as u8;
        n /= 10;
    }
    &buf[i..]
}

/// رسم حرف واحد على VGA عند موضع محدد
///
/// - `col`: عمود 0..79، `row`: صف 0..24
/// - `ch`: حرف ASCII
/// - `fg`: لون النص (0..15)، `bg`: لون الخلفية (0..15)
/// - كلا اللونين مُقَيَّدان بـ 4 بت داخلياً
pub fn draw(col: usize, row: usize, ch: u8, fg: u8, bg: u8) -> u64 {
    let attr   = ((bg & 0x0F) << 4) | (fg & 0x0F);
    let packed = ((attr as u64) << 8) | (ch as u64);
    syscall3(SYS_DRAW, col as u64, row as u64, packed)
}

/// مسح الشاشة كاملاً بلون خلفية محدد
///
/// يُرسل 2000 استدعاء SYS_DRAW — TODO Phase 5: تعويض بـ SYS_CLEAR batch
pub fn clear_screen(bg: u8) -> u64 {
    for row in 0..25usize {
        for col in 0..80usize {
            draw(col, row, b' ', 0x0F, bg);
        }
    }
    0
}
