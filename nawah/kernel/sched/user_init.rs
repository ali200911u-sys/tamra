/// # إطلاق أول عملية User Space (Ring 3)
///
/// ## الخطوات:
/// 1. تخصيص صفحة لكود المستخدم + صفحة لمكدس المستخدم
/// 2. ربطها بعناوين افتراضية عالية (فوق 2GB) مع PTE_USER
/// 3. نسخ الكود الآلي (machine code) لصفحة المستخدم
/// 4. القفز لـ Ring 3 عبر iretq
///
/// ## لماذا عنوان فوق 2GB؟
/// جداول الصفحات الحالية تُغطي أول 2GB بصفحات 2MB ضخمة.
/// لو استخدمنا عنوان ضمن هذا النطاق، VMM لا يستطيع إضافة صفحات 4KB
/// لأن PD entries مشغولة بصفحات ضخمة.
/// عند 2GB+ المنطقة فارغة — VMM ينشئ جداول جديدة بحرية.

use crate::mm;
use crate::mm::vmm;
use crate::arch::x86_64::gdt;

/// عنوان صفحة كود المستخدم (2GB)
const USER_CODE_VIRT: u64 = 0x8000_0000;

/// عنوان صفحة مكدس المستخدم (2GB + 64KB)
const USER_STACK_VIRT: u64 = 0x8001_0000;

/// أعلى مكدس المستخدم (المكدس ينمو للأسفل)
const USER_STACK_TOP: u64 = USER_STACK_VIRT + 4096;

/// إطلاق أول عملية User Space
pub unsafe fn launch_first_user_process() -> Result<(), &'static str> {
    // 1. تخصيص إطارات فيزيائية
    let code_phys = mm::alloc_frame().ok_or("user_init: no frame for code")?;
    let stack_phys = mm::alloc_frame().ok_or("user_init: no frame for stack")?;

    // 2. ربط الصفحات مع PTE_USER (يسمح بوصول Ring 3)
    let user_flags = vmm::PTE_WRITABLE | vmm::PTE_USER;
    vmm::map_page(USER_CODE_VIRT, code_phys, user_flags)?;
    vmm::map_page(USER_STACK_VIRT, stack_phys, user_flags)?;

    // 3. تصفير صفحة الكود ثم نسخ البرنامج
    core::ptr::write_bytes(code_phys as *mut u8, 0, 4096);
    write_user_program(code_phys);

    // 4. القفز لـ Ring 3 عبر iretq
    jump_to_ring3(USER_CODE_VIRT, USER_STACK_TOP);
}

/// كتابة برنامج المستخدم كـ machine code مباشر
///
/// البرنامج:
///   1. يستدعي SYS_WRITE لطباعة "Hello from Ring 3!"
///   2. يستدعي SYS_EXIT للخروج
unsafe fn write_user_program(phys: u64) {
    let base = phys as *mut u8;

    // ── الكود عند offset 0x00 ──────────────────────────────
    let code: &[u8] = &[
        // mov rax, 1 (SYS_WRITE)
        0x48, 0xC7, 0xC0, 0x01, 0x00, 0x00, 0x00,

        // movabs rdi, 0x80000100 (مؤشر الرسالة عند offset 0x100)
        0x48, 0xBF,
        0x00, 0x01, 0x00, 0x80, 0x00, 0x00, 0x00, 0x00,

        // mov rsi, 19 (طول الرسالة)
        0x48, 0xC7, 0xC6, 0x13, 0x00, 0x00, 0x00,

        // syscall
        0x0F, 0x05,

        // mov rax, 0 (SYS_EXIT)
        0x48, 0xC7, 0xC0, 0x00, 0x00, 0x00, 0x00,

        // xor rdi, rdi (exit code = 0)
        0x48, 0x31, 0xFF,

        // syscall
        0x0F, 0x05,

        // jmp $ (لو وصلنا هنا — ما المفروض)
        0xEB, 0xFE,
    ];

    core::ptr::copy_nonoverlapping(code.as_ptr(), base, code.len());

    // ── الرسالة عند offset 0x100 ────────────────────────────
    let msg = b"Hello from Ring 3!\n";
    core::ptr::copy_nonoverlapping(msg.as_ptr(), base.add(0x100), msg.len());
}

/// القفز لـ Ring 3 عبر iretq
///
/// iretq تتوقع على المكدس (من الأعلى للأسفل):
///   [rsp+32] SS
///   [rsp+24] RSP (user)
///   [rsp+16] RFLAGS
///   [rsp+8]  CS
///   [rsp+0]  RIP (user)
#[inline(never)]
unsafe fn jump_to_ring3(entry: u64, user_stack: u64) -> ! {
    core::arch::asm!(
        "push {ss}",       // SS = User Data (0x18 | 3 = 0x1B)
        "push {rsp_user}", // RSP = user stack top
        "push {rflags}",   // RFLAGS = IF=1
        "push {cs}",       // CS = User Code (0x20 | 3 = 0x23)
        "push {rip_user}", // RIP = user entry point
        "iretq",
        ss = in(reg) gdt::USER_DS as u64,
        rsp_user = in(reg) user_stack,
        rflags = in(reg) 0x202u64,  // IF=1
        cs = in(reg) gdt::USER_CS as u64,
        rip_user = in(reg) entry,
        options(noreturn)
    );
}
