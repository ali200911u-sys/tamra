import os

DOCS_DIR = "docs/src/docs/structure/kernel"

def write_doc(path, content):
    full_path = os.path.join(DOCS_DIR, path)
    os.makedirs(os.path.dirname(full_path), exist_ok=True)
    with open(full_path, "w", encoding="utf-8") as f:
        f.write(content)

# 1. interrupts/mod.rs
int_mod_rs = """# ⚡ المقاطعات والأخطاء `interrupts/mod.rs`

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
    out.write_colored("\n[EXCEPTION: PAGE FAULT]\n", Color::White, Color::Red);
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
"""

# 2. drivers/vga.rs
drivers_vga_rs = """# 📺 تعريف الشاشة المبكر `drivers/vga.rs`

هذا الملف يعتبر أرشيفاً للمراحل الأولى من كتابة نظام دجلة (Phase 0).
في الأنظمة الحديثة، النواة الدقيقة (Microkernel) لا تُدير الشاشة، بل تترك ذلك لخادم منفصل `display_server`.
أما في البداية، كنا نحتاج لأداة بسيطة للطباعة على الشاشة لكي نرى الأخطاء ونتتبع مسار العمليات.

## كيف كانت تطبع النواة قديماً؟
```rust
pub struct Writer {
    col: usize, row: usize, fg: Color, bg: Color,
}

impl Writer {
    pub fn write_byte(&mut self, byte: u8) {
        // ... (معالجة السطور الجديدة والانتقال)
        let buffer = self.buffer(); // يشير لعنوان 0xB8000
        unsafe {
            core::ptr::write_volatile(
                &mut buffer.chars[row][col], 
                VgaChar { ascii: byte, color }
            );
        }
    }
}
```
النواة كانت تستخدم كائن `WRITER` عالمي، محمي بـ `spin::Mutex` لكي لا تتداخل الطباعة بين القطع المختلفة.

## لماذا تركنا هذه الطريقة وانتقلنا للـ HAL؟
لأن هذه الطريقة تجعل النواة مرتبطة حرفياً بكلمة `0xB8000`. ماذا لو غيرنا معمارية النظام إلى جهاز لا يملك هذه الذاكرة (مثل أجهزة الهواتف ARM)؟ سينهار كل الكود!

لذلك، تم عزل هذا الكود لاحقاً داخل مجلد `arch/x86_64/vga_output.rs` (الذي ينفذ واجهة `TextOutput` من `hal`)، لكي تبقى النواة الأساسية نظيفة ولا تعرف شيئاً عن العناوين الفيزيائية المزعجة!
"""

write_doc("interrupts/mod.rs.md", int_mod_rs)
write_doc("drivers/vga.rs.md", drivers_vga_rs)

