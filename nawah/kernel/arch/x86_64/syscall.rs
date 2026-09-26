/// # نظام الاستدعاءات (Syscall/Sysret)
///
/// تكوين MSRs لتفعيل تعليمتي syscall/sysret.
///
/// ## MSRs المطلوبة:
/// - EFER.SCE (bit 0): تفعيل syscall — بدونه = #UD!
/// - STAR: مقاطع الـ segments لـ syscall و sysret
/// - LSTAR: عنوان نقطة الدخول
/// - SFMASK: أعلام EFLAGS المُخفاة عند الدخول

const IA32_EFER: u32  = 0xC0000080;
const IA32_STAR: u32  = 0xC0000081;
const IA32_LSTAR: u32 = 0xC0000082;
const IA32_SFMASK: u32 = 0xC0000084;

unsafe fn rdmsr(msr: u32) -> u64 {
    let low: u32;
    let high: u32;
    core::arch::asm!("rdmsr", in("ecx") msr, out("eax") low, out("edx") high, options(nostack, preserves_flags));
    (high as u64) << 32 | low as u64
}

unsafe fn wrmsr(msr: u32, value: u64) {
    let low = value as u32;
    let high = (value >> 32) as u32;
    core::arch::asm!("wrmsr", in("ecx") msr, in("eax") low, in("edx") high, options(nostack, preserves_flags));
}

extern "C" {
    fn syscall_entry();
}

pub unsafe fn init() {
    // 🔴 EFER.SCE — بدونه تعليمة syscall تطلق #UD (Invalid Opcode)!
    // 🔴 EFER.NXE (bit 11) — بدونه المعالج يتجاهل NX bit في جداول الصفحات!
    let efer = rdmsr(IA32_EFER);
    wrmsr(IA32_EFER, efer | (1 << 0) | (1 << 11));  // SCE + NXE

    // STAR: [63:48] = sysret base = 0x10 (Kernel Data selector)
    //       [47:32] = syscall base = 0x08 (Kernel Code selector)
    //
    // حساب sysret:  SS = 0x10 + 8 = 0x18 (User Data) ✅
    //                CS = 0x10 + 16 = 0x20 (User Code) ✅
    // حساب syscall: CS = 0x08 (Kernel Code) ✅
    //                SS = 0x08 + 8 = 0x10 (Kernel Data) ✅
    wrmsr(IA32_STAR, (0x10u64 << 48) | (0x08u64 << 32));

    // LSTAR: عنوان نقطة الدخول (syscall_entry في Assembly)
    wrmsr(IA32_LSTAR, syscall_entry as u64);

    // SFMASK: إخفاء IF (bit 9) عند الدخول — يعطل المقاطعات
    // هذا يحمينا من reentrancy قبل ما نكمل تبديل المكدس
    wrmsr(IA32_SFMASK, 0x200);
}
