import os

def write_doc(path, content):
    full_path = os.path.join("docs/src/docs/nawah/folders_documentation", path)
    os.makedirs(os.path.dirname(full_path), exist_ok=True)
    with open(full_path, "w", encoding="utf-8") as f:
        f.write(content)

# 1. interrupts/mod.rs
int_mod_md = """# ⚡ شبكة الصيد: تشريح `interrupts/mod.rs` (المقاطعات والأخطاء)

بدون هذا الملف، أي خطأ صغير (كقسمة على صفر) سيجعل المعالج يتجمد ويغلق الجهاز فوراً. هذا الملف هو "شبكة الصيد" التي تلتقط الأخطاء قبل أن تدمر النظام!

## 1. جدول طوارئ المعالج (IDT)
نقوم بإنشاء قائمة بالهواتف التي يجب أن يتصل بها المعالج عند حدوث أي طارئ:
```rust
lazy_static! {
    static ref IDT: InterruptDescriptorTable = {
        let mut idt = InterruptDescriptorTable::new();
        // 1. أخطاء النظام (Exceptions)
        idt.breakpoint.set_handler_fn(breakpoint_handler);
        idt.page_fault.set_handler_fn(page_fault_handler);
        // ...

        // 2. إشارات العتاد الخارجية
        // المؤقت الزمني تمت إزاحته إلى رقم 0x20
        idt[TIMER_VECTOR].set_handler_fn(timer_handler);

        idt
    };
}
```

## 2. شاشة الموت المبسطة (Page Fault)
عندما يحاول برنامج اختراق الذاكرة، يحدث `Page Fault`. المعالج يقفز فوراً لهذه الدالة:
```rust
extern "x86-interrupt" fn page_fault_handler(_stack_frame: InterruptStackFrame, _error_code: PageFaultErrorCode) {
    let mut out = VgaTextOutput;
    out.write_colored("\n[EXCEPTION: PAGE FAULT]\n", Color::White, Color::Red);
    loop { x86_64::instructions::hlt(); } // غيبوبة أبدية لإنقاذ الجهاز
}
```
في المستقبل، بدلاً من إدخال النظام في غيبوبة (Kernel Panic)، سيقوم هذا المعالج بـ "قتل" البرنامج المذنب فقط ويترك بقية النظام يعمل بسلام.

## 3. مقاطعة المؤقت (نبضات المجدول)
هذه هي أهم دالة في النظام بأكمله!
```rust
extern "x86-interrupt" fn timer_handler(_stack_frame: InterruptStackFrame) {
    unsafe { crate::sched::tick(); } // 1. المجدول! أرجوك قم بتبديل البرنامج

    // 2. EOI: End Of Interrupt
    unsafe { crate::arch::x86_64::pic::send_eoi(0); }
}
```
**السر العتادي:** إشارة شكر الـ `EOI` إلزامية. إذا لم تشكر العتاد على إرسال النبضة، سيغضب ولن يرسل لك أي نبضات أخرى أبداً وسيتجمد الحاسوب فوراً!
"""

# 2. drivers/vga.rs
drivers_vga_md = """# 📺 الأرشيف الكلاسيكي: تشريح `drivers/vga.rs` (التعريف البدائي)

هذا الملف يعتبر "أثراً تاريخياً" من الأيام الأولى لكتابة النواة، قبل اختراع التجريد العتادي `HAL` وقبل نقل الشاشة إلى خادم مستقل (`display_server`).

## الكتابة المباشرة في الذاكرة (The Hardcoded Way)
في أجهزة x86، كارت الشاشة يراقب العنوان الفيزيائي `0xB8000`. أي شيء يكتب هناك يظهر على الشاشة فوراً!
كنا قد كتبنا كائناً يطبع الحروف ويدير السطور والألوان بطريقة مدمجة جداً داخل النواة:

```rust
pub struct Writer {
    col: usize, row: usize, fg: Color, bg: Color,
}

impl Writer {
    pub fn write_byte(&mut self, byte: u8) {
        // ... (معالجة السطور)
        let buffer = unsafe { &mut *(0xb8000 as *mut Buffer) };
        unsafe {
            // نكتب الحرف مع دمج لون النص ولون الخلفية في بايت واحد (Color Attribute)
            core::ptr::write_volatile(
                &mut buffer.chars[row][col], 
                VgaChar { ascii: byte, color }
            );
        }
    }
}
```

## لماذا هجرناه؟
إذا قررنا تشغيل هذا النظام على جهاز (Raspberry Pi - ARM)، فإن العنوان `0xB8000` قد يكون مخصصاً لشيء آخر تماماً، وسينفجر النظام!
لذلك قمنا بعزل هذا الكود المزعج ونقلناه إلى `arch/x86_64/vga_output.rs` خلف درع الـ `HAL`، لتبقى ملفات النواة نظيفة وتعمل على أي جهاز في العالم بأناقة!
"""

write_doc("interrupts/mod.rs.md", int_mod_md)
write_doc("drivers/vga.rs.md", drivers_vga_md)

