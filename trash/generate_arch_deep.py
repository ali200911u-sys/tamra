import os

DOCS_DIR = "docs/src/docs/nawah/folders_documentation/arch"
os.makedirs(DOCS_DIR, exist_ok=True)

# 1. gdt.rs
gdt_md = """# 🛡️ حارس البوابة: تشريح `arch/gdt.rs`

مرحباً بك في المنطقة العسكرية للنظام! جدول الواصفات العام (Global Descriptor Table - GDT) هو السور الفاصل بين النواة (Ring 0) وبرامج المستخدم (Ring 3). بدون هذا الملف، يمكن لأي برنامج بسيط أن يحذف النواة ويدمر الجهاز.

## 1. الهيكل الأساسي (كيف نقسم العالم؟)
الذاكرة لا تُعطى للبرامج بشكل عشوائي، بل تقسم إلى "مقاطع" (Segments):
```rust
lazy_static! {
    static ref GDT: (GlobalDescriptorTable, Selectors) = {
        let mut gdt = GlobalDescriptorTable::new();
        // مقاطع النواة (Ring 0)
        let kernel_code = gdt.add_entry(Descriptor::kernel_code_segment());
        let kernel_data = gdt.add_entry(Descriptor::kernel_data_segment());
        
        // مقاطع المستخدم (Ring 3)
        let user_data = gdt.add_entry(Descriptor::user_data_segment());
        let user_code = gdt.add_entry(Descriptor::user_code_segment());
        
        // ...
    };
}
```
* **Ring 0 (النواة):** لها مقطع كود وبيانات بصلاحيات مطلقة.
* **Ring 3 (المستخدم):** لها مقطع كود وبيانات بصلاحيات مقيدة. المعالج يمنع هذه المقاطع من تنفيذ تعليمات خطيرة مثل `hlt` أو `in/out`.

## 2. اللغز الرياضي لتعليمة Sysret (سر مهم جداً!)
هل تلاحظ كيف رتبنا مقاطع المستخدم؟ وضعنا `user_data` **قبل** `user_code`!
لماذا لم نضع الكود ثم البيانات مثل النواة؟
* **الجواب (السر الهندسي):** تعليمة العودة السريعة من النواة `sysret` مصممة عتادياً من شركة AMD بطريقة غريبة جداً! فهي تفترض رياضياً أن مقطع (بيانات المستخدم) موجود تماماً قبل مقطع (كود المستخدم) في جدول الـ GDT. إذا قمت بعكس الترتيب، ستنهار النواة فوراً عند أول محاولة لبرنامج للخروج من النواة (General Protection Fault)!

## 3. مقطع الـ TSS (شبكة الأمان للقفز)
عندما يكون المعالج في وضع المستخدم (Ring 3) وتحدث مقاطعة (Interrupt)، كيف سيعرف المعالج أين مكدس النواة (Kernel Stack) لكي يقفز إليه دون أن تتداخل البيانات؟

```rust
let mut tss = TaskStateSegment::new();
tss.privilege_stack_table[0] = {
    const STACK_SIZE: usize = 4096 * 5;
    static mut STACK: [u8; STACK_SIZE] = [0; STACK_SIZE];
    let stack_start = VirtAddr::from_ptr(unsafe { &STACK });
    stack_start + STACK_SIZE // قمة المكدس (ينمو للأسفل)
};
```
الـ TSS (Task State Segment) هو بمثابة "مظلة النجاة". نخبر المعالج هنا: "إذا قفزت من Ring 3 إلى Ring 0، أرجوك اترك مكدس المستخدم فوراً، واستخدم هذا المكدس الآمن الخاص بالنواة حصرياً".

---
### 🎯 الخلاصة
ملف `gdt.rs` ليس مجرد كود للذاكرة، بل هو الدستور الأمني الذي يفرضه المعالج، ونحن هنا نقوم بصياغته بدقة متناهية لتفادي أخطاء الـ Hardware القاتلة.
"""

# 2. pic.rs
pic_md = """# 🚦 شرطي المرور: تشريح `arch/pic.rs`

مرحباً بك في متحكم المقاطعات (Programmable Interrupt Controller - PIC). هذا العتاد هو الذي يستقبل الإشارات الكهربائية من لوحة المفاتيح والماوس والمؤقت، ويخبر المعالج بها.

## المشكلة التاريخية القاتلة (خطيئة شركة IBM)
في الحواسيب القديمة (وإلى يومنا هذا لأسباب التوافق)، صممت IBM المعالج بحيث أن أخطاء النظام (Exceptions) تأخذ الأرقام من `0` إلى `31`.
مثلاً:
* رقم `0` = خطأ القسمة على صفر.
* رقم `14` = Page Fault (شاشة الموت).

ولكن الكارثة هي أن شريحة الـ PIC العتيقة 8259 كانت ترسل مقاطعات العتاد بأسماء من `0` إلى `15`!
إذا ضغطت على زر في الكيبورد (مقاطعة رقم `1`)، المعالج سيظن أن هناك خطأ "Debug Exception" وسينهار النظام!! تداخل قاتل!

## الحل: عملية الترحيل (Remapping)
وظيفة هذا الملف الأساسية هي إصدار أوامر للشريحة العتادية لنقل نطاق المقاطعات العتادية ليبدأ من الرقم `32` (0x20).

```rust
pub const PIC_1_OFFSET: u8 = 32; // إزاحة PIC الرئيسي ليبدأ من 32
pub const PIC_2_OFFSET: u8 = 32 + 8; // PIC الثانوي يبدأ من 40

pub unsafe fn init() {
    let mut pics = ChainedPics::new(PIC_1_OFFSET, PIC_2_OFFSET);
    pics.initialize(); // نأمر العتاد بتطبيق الإزاحة فوراً
}
```

بفضل هذه الأسطر البسيطة، عندما تضغط على لوحة المفاتيح، سيصل المعالج الرقم `33` بدلاً من `1`، وبذلك نفرّق بوضوح بين أخطاء المعالج الخطيرة وإشارات العتاد الطبيعية.
"""

# 3. pit.rs
pit_md = """# 💓 نبض القلب: تشريح `arch/pit.rs`

الـ PIT (Programmable Interval Timer) هو المذبذب الكريستالي الذي يرسل دقات متواصلة للمعالج. بدون هذا الملف، نظام التشغيل سيشغل البرنامج الأول، ولن يتمكن البرنامج الثاني من العمل أبداً (النظام سيتجمد على برنامج واحد)!

## كيف نبرمج النبضات؟
لنفترض أننا نريد تشغيل المجدول 1000 مرة في الثانية (1000Hz). الشريحة העتادية تعمل بتردد ثابت ومجنون وهو `1193182 Hz`.

```rust
pub unsafe fn init() {
    let hz = 1000;
    // نحسب معامل القسمة
    let divisor = 1193182 / hz; 

    // 1. أمر الشريحة (Command Port): "استعدي، سأرسل لك المعامل الجديد"
    let mut cmd = Port::new(0x43);
    cmd.write(0x36_u8); // 0x36 تعني: مولد نبضات متكرر (Square Wave)

    // 2. إرسال المعامل عبر منفذ البيانات (Port 0x40) على دفعتين (Low ثم High)
    let mut data = Port::new(0x40);
    data.write((divisor & 0xFF) as u8);        // البايت الأدنى
    data.write(((divisor >> 8) & 0xFF) as u8); // البايت الأعلى
}
```

## ماذا يحدث بعد ذلك؟
بمجرد تنفيذ هذا الكود، العتاد سيبدأ بإرسال شحنة كهربائية لمعالجك `1000` مرة كل ثانية!
هذه الشحنة تُستقبل في `interrupts/mod.rs` تحت اسم `timer_handler`، والتي بدورها تقوم بإيقاظ الـ Scheduler لتبديل البرنامج.
إنها الآلية التي تجعل حاسوبك قادراً على تشغيل متصفح وملف صوتي في نفس اللحظة (Preemptive Multitasking).
"""

# 4. syscall.rs
syscall_md = """# 🚀 نفق الانطلاق: تشريح `arch/syscall.rs`

في الأنظمة القديمة (مثل Windows XP أو Linux القديم)، كانت البرامج تطلب خدمات من النواة باستخدام المقاطعة `int 0x80`. هذه الطريقة آمنة ولكنها **بطيئة جداً جداً** لأنها تمر عبر جداول وتتحقق من صلاحيات كثيرة.
في المعالجات الحديثة (x86_64)، تم اختراع تعليمة مخصصة وصاروخية تسمى `syscall`.

## كيف تعمل تعليمة `syscall`؟
بدلاً من البحث في الجداول، المعالج يقرأ عنوان النواة من مسجل خاص ومخبأ يسمى `MSR` (Model Specific Register) ويقفز إليه مباشرة بسرعة الضوء!

## تجهيز مسجلات الـ MSR
هذا الملف يقوم بإخبار المعالج: "عندما يكتب أي برنامج كلمة syscall، اقفز فوراً إلى هذه الدالة".

```rust
pub unsafe fn init() {
    // 1. تفعيل الميزة عتادياً في مسجل EFER (تفعيل الإضافة الممتدة)
    let mut efer = Msr::new(0xC000_0080);
    efer.write(efer.read() | 1); // SCE (Syscall Enable) bit

    // 2. تحديد عنوان الدالة التي سيقفز إليها المعالج (نقطة الهبوط)
    let mut lstar = Msr::new(0xC000_0082);
    lstar.write(syscall_entry as u64); // syscall_entry مكتوبة بالأسمبلي!

    // 3. تحديد الصلاحيات (Ring 0 و Ring 3) التي صممناها في الـ GDT
    let mut star = Msr::new(0xC000_0081);
    let kernel_cs = 1; // Segment 1
    let user_cs = 3;   // Segment 3
    star.write(((user_cs << 16) | kernel_cs) << 32);
}
```

## نقطة الهبوط `syscall_entry` (الأسمبلي السحري)
عندما يقفز المعالج، هو لا يحفظ مكدس المستخدم (Stack). لو استخدمنا لغة Rust فوراً، ستنهار الذاكرة!
لذلك النواة تحتوي على كود أسمبلي صغير وظيفته:
1. تبديل مكدس المستخدم (User Stack) بمكدس النواة (Kernel Stack).
2. حفظ جميع مسجلات المستخدم (كي لا تضيع بياناته).
3. استدعاء دالة `syscall_dispatch` المكتوبة بلغة Rust للتعامل مع الطلب.
4. إعادة المسجلات، ثم إطلاق تعليمة `sysret` للعودة السريعة!
"""

# 5. percpu.rs
percpu_md = """# 🧬 الحمض النووي للأنوية: تشريح `arch/percpu.rs`

هذا الملف يمثل الاستعداد للمستقبل (تعدد الأنوية Multi-core).
في الأنظمة متعددة الأنوية (SMP)، كل Core في المعالج ينفذ برنامجاً مختلفاً. 
كيف يمكن للـ Core رقم 1 أن يعرف من هو "برنامجي الحالي" دون أن يتدخل في "البرنامج الحالي" للـ Core رقم 2؟

## الخدعة المعمارية: مسجل `GS`
في معمارية x86_64، هناك مسجلات تُدعى (Segment Registers) مثل `FS` و `GS`. في الأنظمة الحديثة لم نعد نستخدمها لتقسيم الذاكرة، بل نستخدمها كـ "مؤشر خاص لكل نواة عتادية".

```rust
#[repr(C)]
pub struct PerCpuData {
    pub cpu_id: u32,
    pub current_task_id: u64,
    pub kernel_stack_top: u64,
}

pub unsafe fn init_percpu(data_ptr: *const PerCpuData) {
    // نكتب عنوان هيكل البيانات الخاص بهذا الـ Core في مسجل MSR الخاص بالـ GS
    // GS.Base = 0xC0000101
    Msr::new(0xC0000101).write(data_ptr as u64); 
}
```

بفضل هذه التقنية، عندما يريد الـ Scheduler معرفة الـ PID الحالي، فإنه لا يبحث في مصفوفة عامة (Global Array) قد تسبب تداخلاً (Race Condition)، بل يقرأ مباشرة من `GS:current_task_id`. هذا يجعل النظام سريعاً وآمناً عند تفعيل بقية أنوية المعالج!
"""

# 6. vga_output.rs
vga_md = """# 🖥️ بيكاسو النواة: تشريح `arch/vga_output.rs`

هذا الملف هو التطبيق الفعلي (Implementation) لطبقة التجريد العتادي `TextOutput` التي طلبناها في `hal/mod.rs`.

## السحر المباشر للذاكرة
في أجهزة x86 العادية، بطاقة الشاشة تضع نافذة صغيرة في الذاكرة الفيزيائية عند العنوان المكتوب بالدم: `0xB8000`.
كل بايت نضعه في هذه الذاكرة، سيقوم كارت الشاشة فوراً بعرضه على الشاشة، بلا شاشات تحميل ولا تعقيدات!

```rust
const VGA_BUFFER: *mut u8 = 0xB8000 as *mut u8;

pub struct VgaTextOutput;

impl TextOutput for VgaTextOutput {
    fn write_char(&mut self, c: u8) {
        unsafe {
            // البايت الأول: الحرف الفعلي (الآسكي)
            *VGA_BUFFER.add(cursor) = c;
            // البايت الثاني: لون الخلفية ولون النص (مثلاً أبيض على أسود = 0x0F)
            *VGA_BUFFER.add(cursor + 1) = 0x0F;
        }
        cursor += 2; // تحريك المؤشر
    }
}
```

هذا الملف يعزل القذارة العتادية (Hardcoded Memory Addresses) داخل مجلد `arch/x86_64`، لكي تظل بقية النواة نظيفة وتستخدم كائن `out.write_str()` بأناقة تامة.
"""

with open(os.path.join(DOCS_DIR, "gdt.rs.md"), "w", encoding="utf-8") as f:
    f.write(gdt_md)
with open(os.path.join(DOCS_DIR, "pic.rs.md"), "w", encoding="utf-8") as f:
    f.write(pic_md)
with open(os.path.join(DOCS_DIR, "pit.rs.md"), "w", encoding="utf-8") as f:
    f.write(pit_md)
with open(os.path.join(DOCS_DIR, "syscall.rs.md"), "w", encoding="utf-8") as f:
    f.write(syscall_md)
with open(os.path.join(DOCS_DIR, "percpu.rs.md"), "w", encoding="utf-8") as f:
    f.write(percpu_md)
with open(os.path.join(DOCS_DIR, "vga_output.rs.md"), "w", encoding="utf-8") as f:
    f.write(vga_md)

