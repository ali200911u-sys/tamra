/// # مدير الذاكرة الافتراضية (Virtual Memory Manager)
///
/// ## كيف يعمل الـ 4-Level Paging في x86_64؟
///
/// العنوان الافتراضي 48-bit يُقسم هكذا:
/// ```text
/// 63..48  47..39   38..30   29..21   20..12   11..0
/// [sign ] [PML4 ]  [PDP  ]  [PD   ]  [PT   ]  [Offset]
///  16 bit  9 bit    9 bit    9 bit    9 bit    12 bit
/// ```
///
/// المشي في الجداول:
///   CR3 → PML4[idx] → PDP[idx] → PD[idx] → PT[idx] → Physical Frame + Offset
///
/// ## ⚠️ قاعدة حرجة: تصفير الجداول الجديدة
/// أي إطار يُخصص لجدول صفحات **يجب تصفيره فوراً** قبل الاستخدام.
/// بدون ذلك، الـ 511 entries الأخرى قد تحتوي بيانات قديمة مع Present=1
/// مما يسبب corruption صامت يصعب تتبعه.

use core::ptr;

/// أعلام إدخال جدول الصفحات
pub const PTE_PRESENT:  u64 = 1 << 0;   // الصفحة موجودة
pub const PTE_WRITABLE: u64 = 1 << 1;   // قابلة للكتابة
pub const PTE_USER:     u64 = 1 << 2;   // وضع المستخدم (Ring 3)
pub const PTE_HUGE:     u64 = 1 << 7;   // صفحة ضخمة 2MB (في PD فقط)
pub const PTE_NO_EXEC:  u64 = 1 << 63;  // ممنوع التنفيذ

/// حدود مساحة المستخدم — أي عنوان فوقها يرفض
pub const USER_SPACE_END: u64 = 0xC000_0000; // 3GB

/// 🔴 أمان: التحقق من صلاحية مؤشر المستخدم
///
/// يمنع عمليات Ring 3 من تمرير عناوين نواة عبر Syscalls.
/// يتحقق أن:
/// 1. العنوان لا يتجاوز حدود مساحة المستخدم
/// 2. العنوان + الطول لا يتجاوز الحدود (overflow check)
/// 3. الطول ليس صفراً بشكل اختياري
pub fn validate_user_buffer(ptr: u64, len: usize) -> bool {
    if len == 0 { return true; }
    // فحص overflow
    let end = ptr.checked_add(len as u64);
    match end {
        None => false, // overflow = محاولة اختراق
        Some(e) => ptr >= 0x8000_0000 && e <= USER_SPACE_END,
    }
}

/// قناع لاستخراج العنوان الفيزيائي من entry (bits 12..51)
const ADDR_MASK: u64 = 0x000F_FFFF_FFFF_F000;

/// حجم الصفحة
pub const PAGE_SIZE: usize = 4096;

// ── استخراج الفهارس من العنوان الافتراضي ──────────────────────────

/// استخراج فهرس PML4 (bits 39..47)
fn pml4_index(virt: u64) -> usize { ((virt >> 39) & 0x1FF) as usize }

/// استخراج فهرس PDP (bits 30..38)
fn pdp_index(virt: u64) -> usize { ((virt >> 30) & 0x1FF) as usize }

/// استخراج فهرس PD (bits 21..29)
fn pd_index(virt: u64) -> usize { ((virt >> 21) & 0x1FF) as usize }

/// استخراج فهرس PT (bits 12..20)
fn pt_index(virt: u64) -> usize { ((virt >> 12) & 0x1FF) as usize }

// ── قراءة CR3 ─────────────────────────────────────────────────────

/// قراءة عنوان PML4 الحالي من مسجل CR3
pub fn read_cr3() -> u64 {
    let cr3: u64;
    unsafe { core::arch::asm!("mov {}, cr3", out(reg) cr3); }
    cr3 & ADDR_MASK
}

// ── تصفير إطار — القاعدة الذهبية ──────────────────────────────────

/// تصفير إطار كامل (4096 bytes) — **إلزامي** قبل استخدامه كجدول صفحات
///
/// بدون هذا التصفير، الـ entries القديمة قد تحتوي Present=1
/// مما يجعل المعالج يتبع مؤشرات عشوائية → corruption صامت
unsafe fn zero_frame(phys: u64) {
    let ptr = phys as *mut u8;
    ptr::write_bytes(ptr, 0, PAGE_SIZE);
}

// ── الدالة الرئيسية: ربط صفحة ─────────────────────────────────────

/// ربط عنوان افتراضي بإطار فيزيائي
///
/// تمشي في الجداول الأربعة (PML4 → PDP → PD → PT)
/// وتنشئ جداول جديدة (مصفّرة!) عند الحاجة عبر `alloc_frame()`
///
/// # Safety
/// - `virt` يجب أن يكون محاذياً لـ 4KB
/// - `phys` يجب أن يكون محاذياً لـ 4KB
/// - الإطار الفيزيائي يجب أن يكون صالحاً
pub unsafe fn map_page(virt: u64, phys: u64, flags: u64) -> Result<(), &'static str> {
    let pml4_phys = read_cr3();

    // 🔴 إذا الصفحة للمستخدم (PTE_USER)، كل المستويات الوسيطة لازم
    // تحتوي PTE_USER أيضاً — المعالج يتحقق من كل مستوى!
    // هذا آمن: PTE_USER في PML4[0] يسمح بالمرور للـ 512GB كاملة،
    // لكن PDP[0]/PDP[1] (الكيرنل) ما فيها PTE_USER فتبقى محمية.
    let intermediate_flags = if flags & PTE_USER != 0 {
        PTE_PRESENT | PTE_WRITABLE | PTE_USER
    } else {
        PTE_PRESENT | PTE_WRITABLE
    };

    // المشي في المستوى 1: PML4 → PDP
    let pdp_phys = ensure_table(pml4_phys, pml4_index(virt), intermediate_flags)?;

    // المشي في المستوى 2: PDP → PD
    let pd_phys = ensure_table(pdp_phys, pdp_index(virt), intermediate_flags)?;

    // المشي في المستوى 3: PD → PT
    let pt_phys = ensure_table(pd_phys, pd_index(virt), intermediate_flags)?;

    // المستوى 4: كتابة الـ entry النهائي في PT
    let pt = pt_phys as *mut u64;
    let idx = pt_index(virt);
    let entry = pt.add(idx).read_volatile();

    if entry & PTE_PRESENT != 0 {
        return Err("VMM: page already mapped");
    }

    pt.add(idx).write_volatile((phys & ADDR_MASK) | flags | PTE_PRESENT);

    Ok(())
}

/// إزالة ربط صفحة افتراضية + تحديث TLB
pub unsafe fn unmap_page(virt: u64) {
    let pml4_phys = read_cr3();

    // المشي للوصول إلى PT
    let pml4 = pml4_phys as *mut u64;
    let pml4_entry = pml4.add(pml4_index(virt)).read_volatile();
    if pml4_entry & PTE_PRESENT == 0 { return; }

    let pdp = (pml4_entry & ADDR_MASK) as *mut u64;
    let pdp_entry = pdp.add(pdp_index(virt)).read_volatile();
    if pdp_entry & PTE_PRESENT == 0 { return; }

    let pd = (pdp_entry & ADDR_MASK) as *mut u64;
    let pd_entry = pd.add(pd_index(virt)).read_volatile();
    if pd_entry & PTE_PRESENT == 0 { return; }

    let pt = (pd_entry & ADDR_MASK) as *mut u64;
    pt.add(pt_index(virt)).write_volatile(0);

    // تحديث TLB — بدونها المعالج يستخدم النسخة المخبأة القديمة
    core::arch::asm!("invlpg [{}]", in(reg) virt, options(nostack, preserves_flags));
}

// ── دالة مساعدة: ضمان وجود جدول ────────────────────────────────

/// تتحقق من وجود جدول في entry معين.
/// إذا لم يكن موجوداً، تخصص إطاراً جديداً، **تصفّره**، وتكتب الـ entry.
/// تتحقق من وجود جدول في entry معين.
/// إذا لم يكن موجوداً، تخصص إطاراً جديداً، **تصفّره**، وتكتب الـ entry.
unsafe fn ensure_table(table_phys: u64, index: usize, flags: u64) -> Result<u64, &'static str> {
    let table = table_phys as *mut u64;
    let entry = table.add(index).read_volatile();

    if entry & PTE_PRESENT != 0 {
        let missing = flags & !entry;
        if missing != 0 {
            table.add(index).write_volatile(entry | missing);
        }
        Ok(entry & ADDR_MASK)
    } else {
        let new_frame = super::alloc_frame().ok_or("VMM: out of physical memory")?;
        zero_frame(new_frame);
        table.add(index).write_volatile((new_frame & ADDR_MASK) | flags);
        Ok(new_frame)
    }
}

/// 🔴 CVE-N2: ربط صفحة في جدول صفحات محدد (ليس بالضرورة CR3 الحالي)
///
/// مثل map_page لكن يقبل pml4_phys كمعامل
pub unsafe fn map_page_in(pml4_phys: u64, virt: u64, phys: u64, flags: u64) -> Result<(), &'static str> {
    let intermediate_flags = if flags & PTE_USER != 0 {
        PTE_PRESENT | PTE_WRITABLE | PTE_USER
    } else {
        PTE_PRESENT | PTE_WRITABLE
    };

    let pdp_phys = ensure_table(pml4_phys, pml4_index(virt), intermediate_flags)?;
    let pd_phys = ensure_table(pdp_phys, pdp_index(virt), intermediate_flags)?;
    let pt_phys = ensure_table(pd_phys, pd_index(virt), intermediate_flags)?;

    let pt = pt_phys as *mut u64;
    let idx = pt_index(virt);
    let entry = pt.add(idx).read_volatile();
    if entry & PTE_PRESENT != 0 {
        return Err("VMM: page already mapped");
    }
    pt.add(idx).write_volatile((phys & ADDR_MASK) | flags | PTE_PRESENT);
    Ok(())
}

/// 🔴 CVE-N2: إنشاء فضاء عناوين مستقل لعملية جديدة
///
/// ينشئ PML4 جديد ويستنسخ روابط النواة (identity map 0-2GB)
/// بشكل عميق: PML4[0] → PDP جديد → نسخ PDP[0] و PDP[1] فقط
/// هذا يعني:
/// - العملية ترى kernel identity map (للتبديل Ring3→Ring0)
/// - العملية لا ترى صفحات عمليات أخرى
///
/// يرجع العنوان الفيزيائي للـ PML4 الجديد
pub unsafe fn create_user_address_space() -> Result<u64, &'static str> {
    let boot_pml4 = read_cr3();

    // 1. تخصيص PML4 جديد
    let new_pml4_phys = super::alloc_frame().ok_or("VMM: no frame for PML4")?;
    zero_frame(new_pml4_phys);

    // 2. قراءة PDP القديم من PML4[0] في boot
    let boot_pml4_ptr = boot_pml4 as *const u64;
    let boot_pml4_entry0 = boot_pml4_ptr.read_volatile();

    if boot_pml4_entry0 & PTE_PRESENT == 0 {
        return Err("VMM: boot PML4[0] not present");
    }
    let boot_pdp_phys = boot_pml4_entry0 & ADDR_MASK;

    // 3. تخصيص PDP جديد — نسخ فقط entries النواة (PDP[0], PDP[1])
    let new_pdp_phys = super::alloc_frame().ok_or("VMM: no frame for PDP")?;
    zero_frame(new_pdp_phys);

    let boot_pdp = boot_pdp_phys as *const u64;
    let new_pdp = new_pdp_phys as *mut u64;

    // نسخ PDP[0] (0-1GB) و PDP[1] (1-2GB) — kernel identity map
    new_pdp.add(0).write_volatile(boot_pdp.add(0).read_volatile());
    new_pdp.add(1).write_volatile(boot_pdp.add(1).read_volatile());
    // PDP[2+] تبقى فارغة — صفحات المستخدم تُربط لاحقاً عبر map_page_in

    // 4. كتابة PDP الجديد في PML4[0] مع PTE_USER (للسماح بصفحات المستخدم لاحقاً)
    let new_pml4 = new_pml4_phys as *mut u64;
    new_pml4.add(0).write_volatile(
        (new_pdp_phys & ADDR_MASK) | PTE_PRESENT | PTE_WRITABLE | PTE_USER
    );

    Ok(new_pml4_phys)
}
