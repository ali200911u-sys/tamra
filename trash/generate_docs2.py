import os

DOCS_DIR = "docs/src/docs/structure/kernel"

def write_doc(path, content):
    full_path = os.path.join(DOCS_DIR, path)
    os.makedirs(os.path.dirname(full_path), exist_ok=True)
    with open(full_path, "w", encoding="utf-8") as f:
        f.write(content)

# 7. arch/x86_64/vga_output.rs
arch_vga_rs = """# 🖥️ وحدة العرض النصية `arch/x86_64/vga_output.rs`

هل تتذكر طبقة التجريد العتادي `hal/mod.rs` التي عرفنا فيها واجهة `TextOutput` لكي لا تعرف النواة كيف تُطبع الأحرف؟
حسناً، هذا الملف هو **التطبيق الفعلي (Implementation)** لتلك الواجهة على معمارية x86.

## ذاكرة الـ VGA
في حواسيب x86، توجد منطقة خاصة في الذاكرة الفيزيائية تبدأ عند العنوان `0xB8000`. 
أي شيء تكتبه في هذه المنطقة، ستقوم بطاقة العرض (VGA) بقراءته وطباعته فوراً على الشاشة دون الحاجة لأي تعريفات معقدة!

الشاشة تتكون من 80 عمود و 25 صف. كل حرف يأخذ مساحة `بايتين (2 bytes)`:
1. البايت الأول: رمز الحرف (ASCII).
2. البايت الثاني: لون الحرف ولون الخلفية.

## كيف ربطنا الكود بالذاكرة؟
```rust
const VGA_BUFFER: *mut u8 = 0xB8000 as *mut u8; // عنوان شاشة الـ VGA في الذاكرة

pub struct VgaTextOutput;

// تنفيذ أوامر الـ HAL لكي تتمكن النواة من استخدامها
impl TextOutput for VgaTextOutput {
    fn write_char(&mut self, c: u8) {
        unsafe {
            // نكتب الحرف في الموقع الحالي للمؤشر
            *VGA_BUFFER.add(cursor) = c;
            // نكتب اللون (مثلاً أبيض على أسود = 0x0F)
            *VGA_BUFFER.add(cursor + 1) = 0x0F;
        }
        // تحريك المؤشر للأمام
        cursor += 2; 
    }
}
```
عندما تقول النواة `out.write_str("Hello")` في ملف `lib.rs`، يتم استدعاء هذا الكود تلقائياً ليقوم بوضع الأحرف في الذاكرة الفيزيائية `0xB8000` لتظهر على الشاشة أمامك!
"""

# 8. arch/x86_64/percpu.rs
arch_percpu_rs = """# 🧠 الذاكرة الخاصة بكل نواة `arch/x86_64/percpu.rs`

تخيل لو كان لدينا معالج بأربعة أنوية (4 Cores). لو حاول كل Core تغيير المؤشر الحالي للعملية (`current_task`) في نفس الوقت، سيحدث انهيار وتداخل في البيانات.

لكل معالج في معمارية x86_64 مسجل خاص جداً اسمه `GS`. نستخدمه كـ "مؤشر" لمساحة تخزينية سريعة جداً **خاصة بهذا الـ Core فقط** ولا يراها أي Core آخر!

## كيف يعمل الـ Per-CPU؟
```rust
#[repr(C)]
pub struct PerCpuData {
    pub cpu_id: u32,
    pub current_task_id: u64,
    pub kernel_stack_top: u64,
}

pub unsafe fn init_percpu(data_ptr: *const PerCpuData) {
    // نكتب عنوان هيكل البيانات الخاص بهذا الـ Core في مسجل MSR الخاص بالـ GS
    Msr::new(0xC0000101).write(data_ptr as u64); // GS.Base
}
```
بهذه الطريقة، عندما يريد الـ Core الأول معرفة من هو البرنامج الحالي الذي يشغله، لن يبحث في مصفوفة عامة، بل سيقرأ مباشرة من `GS:current_task_id`. هذا يجعل النظام سريعاً جداً وجاهزاً للعمل مع المعالجات الحديثة متعددة الأنوية (SMP).
"""

# 9. arch/x86_64/mod.rs
arch_mod_rs = """# ⚙️ المجمع المعماري `arch/x86_64/mod.rs`

هذا الملف هو بمثابة "مكتب الاستقبال" لمجلد المعمارية بأكمله.
النواة في `core/lib.rs` لا تحتاج لمعرفة تفاصيل `pic` و `pit` و `gdt`. هي فقط تنادي دالة واحدة: `arch::init()`.

ووظيفة هذا الملف هي استدعاء وتشغيل جميع القطع العتادية بالترتيب الصحيح.

## الكود الفعلي (دالة التهيئة)
```rust
pub mod gdt;
pub mod pic;
pub mod pit;
pub mod syscall;
pub mod vga_output;
pub mod percpu;

/// الدالة التي تستدعيها النواة لتهيئة كل عتاد معمارية x86_64
pub unsafe fn init() {
    // 1. تهيئة جدول الواصفات وفصل الصلاحيات (Ring 0 vs Ring 3)
    gdt::init();
    
    // 2. إعادة برمجة متحكم المقاطعات لمنع التداخل مع الأخطاء
    pic::init();
    
    // 3. برمجة المؤقت الزمني ليرسل النبضات للمجدول
    pit::init();
    
    // 4. تفعيل أوامر العودة السريعة syscall لبرامج المستخدم
    syscall::init();
}
```
كما ترى، الملف بسيط جداً ولكنه محوري. هو يخفي كل التعقيد العتادي في المعالجات خلف دالة `init()` بسيطة لكي يسهل على النواة العمل بمرونة.
"""

write_doc("arch/x86_64/vga_output.rs.md", arch_vga_rs)
write_doc("arch/x86_64/percpu.rs.md", arch_percpu_rs)
write_doc("arch/x86_64/mod.rs.md", arch_mod_rs)

