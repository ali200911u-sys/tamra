/// # جدول الواصفات العام (GDT) + مقطع حالة المهمة (TSS)
///
/// ## لماذا GDT جديد؟
/// الـ GDT القديم (في Assembly) يحتوي Null + Kernel Code فقط.
/// للانتقال لـ Ring 3 نحتاج: Kernel Data + User Code + User Data + TSS.
///
/// ## ترتيب الإدخالات (حرج لـ sysret!)
/// | Idx | Selector | الوصف        | DPL |
/// |-----|----------|-------------|-----|
/// | 0   | 0x00     | Null        | -   |
/// | 1   | 0x08     | Kernel Code | 0   |
/// | 2   | 0x10     | Kernel Data | 0   |
/// | 3   | 0x18     | User Data   | 3   |
/// | 4   | 0x20     | User Code   | 3   |
/// | 5-6 | 0x28     | TSS (128b)  | 0   |
///
/// User Data قبل User Code لأن sysret تحسب:
///   SS = STAR[63:48] + 8,  CS = STAR[63:48] + 16

use core::mem::size_of;

pub const KERNEL_CS: u16 = 0x08;
pub const KERNEL_DS: u16 = 0x10;
pub const USER_DS: u16   = 0x18 | 3;  // DPL=3
pub const USER_CS: u16   = 0x20 | 3;  // DPL=3
pub const TSS_SEL: u16   = 0x28;

/// مكدس Double Fault منفصل (4KB)
static mut DOUBLE_FAULT_STACK: [u8; 4096] = [0; 4096];

/// TSS — يجب أن يكون `static mut` لتحديث rsp0 عند كل context switch
#[repr(C, packed)]
pub struct Tss {
    _reserved0: u32,
    pub rsp0_low: u32,    // أهم حقل! مكدس النواة عند Ring3→Ring0
    pub rsp0_high: u32,
    pub rsp1_low: u32,
    pub rsp1_high: u32,
    pub rsp2_low: u32,
    pub rsp2_high: u32,
    _reserved1: u64,
    pub ist1_low: u32,    // مكدس Double Fault
    pub ist1_high: u32,
    pub ist2_low: u32,
    pub ist2_high: u32,
    pub ist3_low: u32,
    pub ist3_high: u32,
    pub ist4_low: u32,
    pub ist4_high: u32,
    pub ist5_low: u32,
    pub ist5_high: u32,
    pub ist6_low: u32,
    pub ist6_high: u32,
    pub ist7_low: u32,
    pub ist7_high: u32,
    _reserved2: u64,
    _reserved3: u16,
    pub iopb_offset: u16,
}

#[no_mangle]
pub static mut TSS: Tss = Tss {
    _reserved0: 0,
    rsp0_low: 0, rsp0_high: 0,
    rsp1_low: 0, rsp1_high: 0,
    rsp2_low: 0, rsp2_high: 0,
    _reserved1: 0,
    ist1_low: 0, ist1_high: 0,
    ist2_low: 0, ist2_high: 0,
    ist3_low: 0, ist3_high: 0,
    ist4_low: 0, ist4_high: 0,
    ist5_low: 0, ist5_high: 0,
    ist6_low: 0, ist6_high: 0,
    ist7_low: 0, ist7_high: 0,
    _reserved2: 0, _reserved3: 0,
    iopb_offset: size_of::<Tss>() as u16,
};

/// تحديث TSS.rsp0 — يُستدعى عند كل context switch
pub unsafe fn set_tss_rsp0(kernel_stack: u64) {
    TSS.rsp0_low = kernel_stack as u32;
    TSS.rsp0_high = (kernel_stack >> 32) as u32;
}

// ── GDT ──────────────────────────────────────────────────────────────

#[repr(C, packed)]
struct GdtEntry(u64);

#[repr(C, packed)]
struct GdtPointer {
    limit: u16,
    base: u64,
}

/// 7 إدخالات: Null + KCode + KData + UData + UCode + TSS(2 entries)
static mut GDT: [u64; 7] = [0; 7];

pub unsafe fn init(kernel_stack: u64) {
    // إعداد TSS
    let df_stack_top = DOUBLE_FAULT_STACK.as_ptr() as u64 + 4096;
    TSS.ist1_low = df_stack_top as u32;
    TSS.ist1_high = (df_stack_top >> 32) as u32;
    set_tss_rsp0(kernel_stack);

    let tss_addr = &TSS as *const Tss as u64;
    let tss_size = (size_of::<Tss>() - 1) as u64;

    // بناء GDT
    GDT[0] = 0;                                           // Null
    GDT[1] = 0x00AF_9A00_0000_FFFF;  // Kernel Code: L=1, D=0, P=1, DPL=0, Type=Execute/Read
    GDT[2] = 0x00CF_9200_0000_FFFF;  // Kernel Data: P=1, DPL=0, Type=Read/Write
    GDT[3] = 0x00CF_F200_0000_FFFF;  // User Data:   P=1, DPL=3, Type=Read/Write
    GDT[4] = 0x00AF_FA00_0000_FFFF;  // User Code:   L=1, D=0, P=1, DPL=3, Type=Execute/Read

    // TSS descriptor (128-bit = إدخالين)
    let tss_low: u64 =
        (tss_size & 0xFFFF)                       // Limit 15:0
        | ((tss_addr & 0xFFFF) << 16)             // Base 15:0
        | (((tss_addr >> 16) & 0xFF) << 32)       // Base 23:16
        | (0x89u64 << 40)                         // Type=Available TSS, P=1
        | (((tss_size >> 16) & 0xF) << 48)        // Limit 19:16
        | (((tss_addr >> 24) & 0xFF) << 56);      // Base 31:24
    let tss_high: u64 = tss_addr >> 32;            // Base 63:32

    GDT[5] = tss_low;
    GDT[6] = tss_high;

    // تحميل GDT
    let gdt_ptr = GdtPointer {
        limit: (GDT.len() * 8 - 1) as u16,
        base: GDT.as_ptr() as u64,
    };

    core::arch::asm!(
        "lgdt [{}]",
        in(reg) &gdt_ptr,
        options(readonly, nostack, preserves_flags)
    );

    // إعادة تحميل CS عبر far return
    core::arch::asm!(
        "push {kcs}",
        "lea {tmp}, [rip + 2f]",
        "push {tmp}",
        "retfq",
        "2:",
        kcs = in(reg) KERNEL_CS as u64,
        tmp = lateout(reg) _,
    );

    // تحميل بقية الـ segment registers
    core::arch::asm!(
        "mov ds, {0:x}",
        "mov es, {0:x}",
        "mov ss, {0:x}",
        in(reg) KERNEL_DS,
        options(nostack, preserves_flags)
    );

    // تحميل GS/FS بصفر (per-CPU يُعد لاحقاً عبر MSR)
    core::arch::asm!(
        "mov fs, {0:x}",
        "mov gs, {0:x}",
        in(reg) 0u16,
        options(nostack, preserves_flags)
    );

    // تحميل TSS
    core::arch::asm!(
        "ltr {0:x}",
        in(reg) TSS_SEL,
        options(nostack, preserves_flags)
    );
}
