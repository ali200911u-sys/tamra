# 🧠 `kernel/core/lib.rs` (العقل المدبر للنواة)

مرحباً بك في **القلب النابض** لنظام تشغيل QOS! هذا الملف هو الجذر الأساسي الذي يربط جميع الأنظمة ببعضها البعض، وهو أول كود Rust يتم تنفيذه بعد أن يُقلع الجهاز.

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
    out.write_colored("QOS Booting...
", Color::LightCyan, Color::Black);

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
نظام QOS يعتمد معمارية الـ Microkernel. النواة لا تحتوي على تعريفات شاشة أو ملفات، بل تطلق **خوادم** (Servers) لتقوم بذلك في Ring 3!

### أ. إطلاق خادم الـ `init` (PID 1)
```rust
    // تحميل خادم init (عبر تضمين ملف ELF المجمع)
    static INIT_ELF: &[u8] = include_bytes!(
        "../../../services/init/target/x86_64-qos-kernel-user/release/init"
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
