/// # بيانات خاصة بالمعالج (Per-CPU Data)
///
/// تُستخدم عبر GS segment أثناء syscall entry لتبديل المكدس.
/// العنوان يُحمل في IA32_KERNEL_GS_BASE (0xC0000102) — ليس GS_BASE!
/// لأن swapgs يبادل GS.base مع KERNEL_GS_BASE.

#[repr(C)]
pub struct PerCpu {
    pub kernel_rsp: u64,       // [gs:0]  مكدس النواة للعملية الحالية
    pub user_rsp: u64,         // [gs:8]  مكان مؤقت لحفظ RSP المستخدم
    pub current_task_ptr: u64, // [gs:16] مؤشر للعملية الحالية
}

#[no_mangle]
pub static mut PER_CPU: PerCpu = PerCpu {
    kernel_rsp: 0,
    user_rsp: 0,
    current_task_ptr: 0,
};

/// MSR addresses
const IA32_GS_BASE: u32 = 0xC0000101;
const IA32_KERNEL_GS_BASE: u32 = 0xC0000102;

unsafe fn wrmsr(msr: u32, value: u64) {
    let low = value as u32;
    let high = (value >> 32) as u32;
    core::arch::asm!("wrmsr", in("ecx") msr, in("eax") low, in("edx") high, options(nostack, preserves_flags));
}

/// تهيئة Per-CPU — يُستدعى بعد GDT
pub unsafe fn init(kernel_stack: u64) {
    PER_CPU.kernel_rsp = kernel_stack;

    // 🔴 KERNEL_GS_BASE — ليس GS_BASE!
    // swapgs يبادل GS.base مع KERNEL_GS_BASE
    // فلازم نحط عنوان PerCpu في KERNEL_GS_BASE
    let percpu_addr = &PER_CPU as *const PerCpu as u64;
    wrmsr(IA32_KERNEL_GS_BASE, percpu_addr);

    // GS_BASE = 0 (لوضع المستخدم)
    wrmsr(IA32_GS_BASE, 0);
}

/// تحديث مكدس النواة في Per-CPU (عند context switch)
pub unsafe fn set_kernel_rsp(rsp: u64) {
    PER_CPU.kernel_rsp = rsp;
}
