import os

DOCS_DIR = "docs/src/docs/structure/kernel"

def write_doc(path, content):
    full_path = os.path.join(DOCS_DIR, path)
    os.makedirs(os.path.dirname(full_path), exist_ok=True)
    with open(full_path, "w", encoding="utf-8") as f:
        f.write(content)

# 1. lib.rs
lib_rs = """# 🧠 `kernel/core/lib.rs` (العقل المدبر للنواة)

مرحباً بك في **القلب النابض** لنظام تشغيل دجلة! هذا الملف هو الجذر الأساسي الذي يربط جميع الأنظمة ببعضها البعض، وهو أول كود Rust يتم تنفيذه بعد أن يُقلع الجهاز.

لقد طلبتم تفصيلاً أعمق، وهنا نغوص في الكود الفعلي لنرى كيف تعمل النواة!

---

## 1. إعدادات بيئة Rust (The Setup)
```rust
#![no_std]
#![no_main]
#![feature(alloc_error_handler)]
#![feature(panic_info_message)]
```
- `#![no_std]` و `#![no_main]`: تخبر Rust أننا نبني نظام تشغيل من الصفر (Bare-metal)، أي لا توجد مكتبات قياسية ولا يوجد نظام تشغيل آخر يعين نقطة الدخول `main`. نحن النظام نفسه!
- `#![feature(...)]`: نستدعي ميزات متقدمة من مترجم Rust للتحكم بالأخطاء الفادحة وحجز الذاكرة.

## 2. نقطة البداية `kernel_main`
هذه الدالة تستقبل `mb2_ptr` (عنوان ترويسة الإقلاع) وتقوم بربط مكونات النواة بترتيب زمني صارم جداً:

```rust
#[no_mangle]
pub extern "C" fn kernel_main(mb2_ptr: u64) -> ! {
    let mut out = VgaTextOutput;
    out.clear();
    out.write_colored("Dijlah OS Booting...\n", Color::LightCyan, Color::Black);

    // 1. تهيئة جدول المقاطعات (IDT)
    interrupts::init();

    // 2. تهيئة الذاكرة (Physical & Virtual)
    unsafe { mm::init(mb2_ptr); }

    // 3. تفعيل الـ Heap للـ Allocations
    mm::heap::init_heap();

    // 4. تهيئة العتاد الخاص بالمعمارية (GDT, PIC, PIT, Syscalls)
    unsafe { arch::init(); }

    // 5. تهيئة المجدول (Task Scheduler)
    unsafe { sched::init(); }
```
> **لماذا هذا الترتيب؟** لا يمكنك استخدام الـ `Heap` قبل تشغيل الذاكرة `mm::init`، ولا يمكنك تشغيل `arch::init` (الذي يتضمن المؤقت الزمني `PIT`) قبل أن تكون المقاطعات `interrupts` مستعدة لاستقبال النبضات!

---

## 3. إطلاق الخدمات في فضاء المستخدم (Microkernel Spawning)
نظام دجلة يعتمد معمارية الـ Microkernel. النواة لا تحتوي على تعريفات شاشة أو ملفات، بل تطلق **خوادم** (Servers) لتقوم بذلك في Ring 3!

### أ. إطلاق خادم الـ `init` (PID 1)
```rust
    // تحميل خادم init (عبر تضمين ملف ELF المجمع)
    static INIT_ELF: &[u8] = include_bytes!(
        "../../../services/init/target/x86_64-nawah-user/release/init"
    );

    let init_pid = unsafe { sched::spawn_from_elf(INIT_ELF) }.unwrap();
```
هذا الكود يحمل كود الـ `init` ويضعه في الذاكرة المعزولة الخاصة به، ثم يعطيه رقم تعريف `PID`.

### ب. إطلاق خادم الملفات وتوصيله (IPC Pairing)
```rust
    static VFS_ELF: &[u8] = include_bytes!(".../vfs_server");
    let vfs_pid = unsafe { sched::spawn_from_elf(VFS_ELF) }.unwrap();

    // ربط منافذ الـ IPC بين init و vfs_server
    if let (Some(init_slot), Some(vfs_slot)) = unsafe {(
        sched::find_task_slot(init_pid),
        sched::find_task_slot(vfs_pid),
    )} {
        unsafe { sched::kernel_grant_port_pair(init_slot, vfs_slot); }
    }
```
هنا يحدث **السحر الأمني**: النواة تمنح برنامجي `init` و `vfs_server` منفذ اتصال مباشر (IPC Port Pair) ليتحدثوا حصراً مع بعضهم البعض. البرامج الأخرى لا تستطيع التدخل في هذه المحادثة! تتم نفس العملية مع `display_server`.

---

## 4. إرخاء المعالج (The Idle Loop)
```rust
    // السماح للمقاطعات العتادية بالعمل!
    unsafe { core::arch::asm!("sti"); }
    
    // وضع المعالج في وضع النوم وتوفير الطاقة
    loop { unsafe { core::arch::asm!("hlt"); } }
}
```
الأمر `sti` يفتح الباب للمقاطعات (كالمؤقت الزمني ولوحة المفاتيح). بعدها تدخل النواة في حلقة لا نهائية وتستخدم الأمر `hlt` (Halt). هذا يجعل المعالج ينام ولا يستهلك الكهرباء حتى تأتي مقاطعة توقظه ليعمل المجدول ويقوم بتبديل البرامج.
"""

# 2. hal.md (Hardware Abstraction Layer)
hal_mod_rs = """# 🔌 طبقة التجريد العتادي `hal/mod.rs`

مجلد الـ `HAL` (Hardware Abstraction Layer) هو الجدار الفاصل بين "منطق النواة" و "العتاد الفعلي". النواة لا يجب أبداً أن تعرف ما هو الـ VGA أو الـ Serial Port، بل يجب أن تعرف فقط أن هناك شيئاً يمكنه **طباعة النصوص**.

## لماذا نستخدم الـ HAL؟
إذا أردنا غداً تغيير النظام ليعمل على معمارية ARM أو Raspberry Pi بدلاً من x86، فلن نضطر لتعديل كود النواة الأساسي في `core`! سنقوم فقط بإعادة كتابة تطبيقات الـ HAL للعتاد الجديد.

## الواجهة `TextOutput`
```rust
pub enum Color {
    Black = 0, Blue, Green, Cyan, Red, Magenta, Brown, LightGray,
    DarkGray, LightBlue, LightGreen, LightCyan, LightRed, Pink, Yellow, White,
}

pub trait TextOutput {
    fn write_char(&mut self, c: u8);
    fn write_str(&mut self, s: &str);
    fn write_colored(&mut self, s: &str, fg: Color, bg: Color);
    fn clear(&mut self);
}
```
هنا، نحن نُعرّف "عقداً" (Trait) يُلزم أي معمارية (مثلاً `arch/x86_64`) بأن توفر شاشة قادرة على تنفيذ هذه الدوال. 

الآن، كود النواة الرئيسي يستخدم `TextOutput` فقط دون أن يعرف كيف تُطبع الأحرف فعلياً في الشاشة!
"""

# 3. arch/x86_64/gdt.rs
arch_gdt_rs = """# 🛡️ جدول الواصفات العام `arch/x86_64/gdt.rs`

الـ GDT (Global Descriptor Table) هو نظام الحماية الأساسي في معمارية x86. وظيفته في نظام دجلة هي **تقسيم الذاكرة إلى مناطق آمنة ومناطق خطرة**.

## كيف يعمل؟
في النظام، لدينا `Ring 0` وهو مخصص للنواة (له كل الصلاحيات)، و `Ring 3` المخصص لبرامج المستخدمين (محدود الصلاحيات).
لكي ننتقل من النواة إلى المستخدم، المعالج يحتاج لمعرفة أين تبدأ الذاكرة الخاصة بالمستخدم؟ هذه المعلومات تُسجل في الـ GDT.

## ترتيب الواصفات السري (Sysret)
```rust
lazy_static! {
    static ref GDT: GlobalDescriptorTable = {
        let mut gdt = GlobalDescriptorTable::new();
        let code_sel = gdt.add_entry(Descriptor::kernel_code_segment()); // الفهرس 1
        let data_sel = gdt.add_entry(Descriptor::kernel_data_segment()); // الفهرس 2
        
        let user_data_sel = gdt.add_entry(Descriptor::user_data_segment()); // الفهرس 3
        let user_code_sel = gdt.add_entry(Descriptor::user_code_segment()); // الفهرس 4
        // ... TSS
        gdt
    };
}
```
> **لماذا هذا الترتيب تحديداً؟** تعليمات العودة من مقاطعات النظام `sysret` تقوم بحساب رياضي سريع لتحديد الذاكرة بدل البحث عنها! تشترط هذه التعليمة عتادياً أن يكون واصف بيانات المستخدم `user_data` يسبق واصف كود المستخدم `user_code` مباشرة.

## مقطع المهمة `TSS`
```rust
let mut tss = TaskStateSegment::new();
tss.privilege_stack_table[0] = VirtAddr::new(0); // مكدس النواة (يُحدث مع كل Context Switch)
```
الـ TSS هو المكان الذي ينظر إليه المعالج عند حدوث مقاطعة أثناء عمل برنامج في Ring 3. يقول للمعالج: "عندما تترك برنامج المستخدم، استعمل هذا المكدس (Stack) الخاص بالنواة لكي لا يخترقك المستخدم!"
"""

# 4. arch/x86_64/pic.rs
arch_pic_rs = """# 🎛️ متحكم المقاطعات القديم `arch/x86_64/pic.rs`

شريحة الـ PIC (Programmable Interrupt Controller) هي الشريحة المسؤولة عن استقبال الإشارات من العتاد (مثل الكيبورد، الفأرة، والمؤقت) وإخبار المعالج بأن هناك شيئاً يحتاج لانتباهه.

## المشكلة في تصميم x86
تاريخياً، شركة IBM جعلت شريحة الـ PIC ترسل المقاطعات بأرقام تبدأ من 0 وحتى 15.
ولكن المشكلة أن معالجات Intel حجزت الأرقام من 0 إلى 31 للإبلاغ عن الأخطاء (Exceptions مثل القسمة على صفر، أو Page Fault).

إذا تركنا الـ PIC كما هو، فإنه إذا ضغطت على لوحة المفاتيح (رقم المقاطعة 1)، سيعتقد المعالج أن هناك خطأ "Debug Exception" وسينهار النظام!

## إعادة برمجة الشريحة (Remapping)
وظيفة هذا الملف هي التواصل مع منافذ الـ PIC العتادية (`0x20` و `0xA0`) وإعادة برمجتها:
```rust
const PIC_1_OFFSET: u8 = 32; // إزاحة أرقام المقاطعات لتبدأ من 32

pub unsafe fn init() {
    let mut pics = ChainedPics::new(PIC_1_OFFSET, PIC_1_OFFSET + 8);
    pics.initialize();
}
```
هذا يعني أن العتاد أصبح الآن يرسل إشاراته بدءاً من الرقم 32 (فارغ من الأخطاء)، وبالتالي لوحة المفاتيح أصبحت ترسل المقاطعة رقم `33` بدلاً من `1`، وبذلك نحل التداخل!
"""

# 5. arch/x86_64/pit.rs
arch_pit_rs = """# ⏱️ المؤقت الزمني `arch/x86_64/pit.rs`

الـ PIT (Programmable Interval Timer) هو الساعة أو "النبض" الداخلي للنظام. بدونه، لن يستطيع النظام سحب الصلاحيات من برنامج ما لإعطائها لبرنامج آخر (وهو ما يُعرف بالـ Preemptive Multitasking).

## كيف يعمل؟
نبرمج هذه الشريحة العتادية لترسل مقاطعة (Interrupt) بتردد معين، مثلاً 1000 مرة في الثانية (1000Hz).
عندما يستقبل المعالج هذه المقاطعة، فإنه يتوقف عن تنفيذ كود المستخدم الحالي، ويقفز إلى كود "المجدول" (Scheduler) في النواة. 
المجدول ينظر ويقول: "لقد أخذ هذا البرنامج وقته الكافي، سأنتقل الآن للبرنامج التالي!"

```rust
pub unsafe fn init() {
    let divisor = 1193182 / 1000; // 1000 Hz
    let mut cmd_port = Port::new(0x43);
    let mut data_port = Port::new(0x40);

    // أمر الـ PIT بتكرار النبضة باستمرار
    cmd_port.write(0x36_u8);
    
    // إرسال سرعة النبضة (الجزء الأدنى ثم الأعلى)
    data_port.write((divisor & 0xFF) as u8);
    data_port.write((divisor >> 8) as u8);
}
```
هذا الكود القصير جداً هو الذي يمنح نظام دجلة الحياة والحركة!
"""

# 6. arch/x86_64/syscall.rs
arch_syscall_rs = """# 🌉 نداءات النظام `arch/x86_64/syscall.rs`

نداءات النظام (Syscalls) هي الطريقة الوحيدة الآمنة والشرعية لبرنامج المستخدم (Ring 3) أن يطلب خدمة من النواة (Ring 0).

## لماذا لا نستعمل المقاطعات (Int 0x80)؟
قديماً كانت الأنظمة تستخدم الأمر `int 0x80` لطلب النواة. ولكن المعالجات الحديثة (x86_64) وفرت أمرين سريعين جداً `syscall` للذهاب للنواة، و `sysret` للعودة للمستخدم.

## تجهيز المعالج لاستقبال الـ Syscalls
يجب على النواة تعبئة بعض المسجلات العتادية الخاصة (MSRs) لكي يعرف المعالج أين يذهب عندما يضغط المستخدم زر الـ `syscall`:

```rust
pub unsafe fn init() {
    // 1. أين الكود الذي سيعالج النداء؟ (عنوان دالة syscall_entry في الـ Assembly)
    LSTAR::write(VirtAddr::new(syscall_entry as u64));

    // 2. ما هي إعدادات المقاطع (CS/SS) المطلوبة للقفز السريع؟
    STAR::write(
        UserCS::new(0x1B).unwrap(), // User CS
        UserDS::new(0x23).unwrap(), // User DS
        KernelCS::new(0x08).unwrap(), // Kernel CS
        KernelDS::new(0x10).unwrap()  // Kernel DS
    );

    // 3. تفعيل الأوامر العتادية
    EFER::update(|flags| flags.insert(EferFlags::SYSTEM_CALL_EXTENSIONS));
}
```
من خلال هذا الملف، نحن نُسلك جسراً سريعاً جداً يسمح للتطبيقات (مثل `display_server`) بإرسال واستقبال رسائل الـ IPC بأقصى سرعة ممكنة دون المرور عبر بوابات المقاطعات البطيئة!
"""

write_doc("core/lib.rs.md", lib_rs)
write_doc("hal/mod.rs.md", hal_mod_rs)
write_doc("arch/x86_64/gdt.rs.md", arch_gdt_rs)
write_doc("arch/x86_64/pic.rs.md", arch_pic_rs)
write_doc("arch/x86_64/pit.rs.md", arch_pit_rs)
write_doc("arch/x86_64/syscall.rs.md", arch_syscall_rs)

