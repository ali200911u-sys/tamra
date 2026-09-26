# ⚡ المقاطعات والأخطاء `interrupts/mod.rs`

هل سبق أن ظهرت لك "شاشة الموت الزرقاء" (BSOD) في ويندوز؟ أو رسالة "Segmentation Fault" في لينكس؟ 
هذا الملف هو المسؤول الأول عن التقاط هذه الأخطاء قبل أن ينفجر المعالج! كما أنه المسؤول عن التقاط الإشارات العتادية (مثل المؤقت הזمني).

## 1. جدول المقاطعات (IDT)
المعالج يحتاج إلى "جدول طوارئ" (Interrupt Descriptor Table). إذا حدث شيء طارئ، يبحث المعالج في هذا الجدول ليعرف أي دالة يجب أن ينفذها.

```rust
lazy_static! {
    static ref IDT: InterruptDescriptorTable = {
        let mut idt = InterruptDescriptorTable::new();
        // 1. أخطاء المعالج (Exceptions)
        idt.breakpoint.set_handler_fn(breakpoint_handler);
        idt.double_fault.set_handler_fn(double_fault_handler);
        idt.general_protection_fault.set_handler_fn(gpf_handler);
        idt.page_fault.set_handler_fn(page_fault_handler);

        // 2. مقاطعات العتاد الخارجية (IRQs)
        // المؤقت الزمني تمت إزاحته إلى رقم 0x20
        idt[TIMER_VECTOR].set_handler_fn(timer_handler);

        idt
    };
}
```

## 2. معالجات الأخطاء (Exception Handlers)
ماذا لو حاول برنامج كتابة بيانات في ذاكرة لا يملكها؟ المعالج سيولد `Page Fault` ويقفز فوراً لهذه الدالة في النواة:
```rust
extern "x86-interrupt" fn page_fault_handler(_stack_frame: InterruptStackFrame, _error_code: PageFaultErrorCode) {
    let mut out = VgaTextOutput;
    out.write_colored("
[EXCEPTION: PAGE FAULT]
", Color::White, Color::Red);
    loop { x86_64::instructions::hlt(); }
}
```
هذه هي النسخة المبسطة لشاشة الموت الخاصة بنا. تطبع رسالة باللون الأحمر وتوقف النظام لمنع أي تدمير للبيانات! (في المستقبل، بدلاً من إيقاف النظام، النواة ستقوم بـ "قتل" البرنامج المذنب فقط).

## 3. مقاطعة المؤقت الزمني (Timer Handler)
هذا هو أهم سطور في النظام بأكمله! المؤقت العتادي يرسل نبضة (مثلاً 1000 مرة بالثانية)، وهنا تتلقاها النواة:
```rust
extern "x86-interrupt" fn timer_handler(_stack_frame: InterruptStackFrame) {
    // 1. نخبر المجدول أن الوقت انتهى، ليقوم بتجميد البرنامج الحالي وتشغيل غيره
    unsafe { crate::sched::tick(); }

    // 2. شكر وإخلاء طرف (EOI)
    unsafe { crate::arch::x86_64::pic::send_eoi(0); }
}
```
إشارة الـ `EOI (End Of Interrupt)` ضرورية جداً. إذا نسينا كتابتها، فإن العتاد سيقول "النواة مشغولة جداً، لن أرسل نبضات أخرى!" وسيتجمد النظام تماماً بعد أول نبضة!
