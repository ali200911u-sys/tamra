/// # وحدة تحكم المقاطعات القابلة للبرمجة (8259 PIC)
///
/// ## لماذا إعادة التوجيه (Remap)?
/// الـ PIC افتراضياً يوجّه IRQ0-7 إلى vectors 8-15 — نفس نطاق
/// أخطاء المعالج (Double Fault=8, GPF=13). بدون إعادة التوجيه،
/// أول تيك تايمر يتصادم مع IDT entry لخطأ معالج حقيقي.
///
/// نعيد التوجيه لـ vectors 0x20-0x2F (32-47).

/// بداية vectors الـ Master PIC (IRQ 0-7)
pub const PIC1_OFFSET: u8 = 0x20; // 32
/// بداية vectors الـ Slave PIC (IRQ 8-15)
pub const PIC2_OFFSET: u8 = 0x28; // 40

/// vector رقم IRQ0 (Timer)
pub const TIMER_INTERRUPT_ID: u8 = PIC1_OFFSET;

// Ports
const PIC1_COMMAND: u16 = 0x20;
const PIC1_DATA: u16    = 0x21;
const PIC2_COMMAND: u16 = 0xA0;
const PIC2_DATA: u16    = 0xA1;

/// كتابة byte لـ I/O port
unsafe fn outb(port: u16, val: u8) {
    core::arch::asm!("out dx, al", in("dx") port, in("al") val, options(nostack, preserves_flags));
}

/// قراءة byte من I/O port
unsafe fn inb(port: u16) -> u8 {
    let val: u8;
    core::arch::asm!("in al, dx", in("dx") port, out("al") val, options(nostack, preserves_flags));
    val
}

/// تأخير قصير (I/O port 0x80 يُستخدم تقليدياً لهذا الغرض)
unsafe fn io_wait() {
    outb(0x80, 0);
}

/// إعادة برمجة الـ PIC
///
/// ICW1: Initialize + ICW4 needed
/// ICW2: Vector offset
/// ICW3: Master/Slave wiring
/// ICW4: 8086 mode
pub unsafe fn init() {
    // حفظ masks الحالية
    let mask1 = inb(PIC1_DATA);
    let mask2 = inb(PIC2_DATA);

    // ICW1: بدء التهيئة (cascade mode + ICW4 needed)
    outb(PIC1_COMMAND, 0x11); io_wait();
    outb(PIC2_COMMAND, 0x11); io_wait();

    // ICW2: Vector offsets
    outb(PIC1_DATA, PIC1_OFFSET); io_wait();  // Master: IRQ0 → vector 0x20
    outb(PIC2_DATA, PIC2_OFFSET); io_wait();  // Slave:  IRQ8 → vector 0x28

    // ICW3: Master/Slave wiring
    outb(PIC1_DATA, 0x04); io_wait();  // Slave on IRQ2 (bit 2)
    outb(PIC2_DATA, 0x02); io_wait();  // Slave cascade identity = 2

    // ICW4: 8086 mode
    outb(PIC1_DATA, 0x01); io_wait();
    outb(PIC2_DATA, 0x01); io_wait();

    // تفعيل IRQ0 (Timer) فقط — تعطيل البقية
    outb(PIC1_DATA, 0xFE);  // Master: كل شيء معطل ما عدا bit 0 (IRQ0)
    outb(PIC2_DATA, 0xFF);  // Slave: كل شيء معطل
}

/// إرسال EOI (End-Of-Interrupt) — 🔴 إلزامي بعد كل IRQ!
/// بدونه الـ PIC يعتبر المقاطعة "قيد المعالجة" ولا يرسل IRQs جديدة.
pub unsafe fn send_eoi(irq: u8) {
    if irq >= 8 {
        outb(PIC2_COMMAND, 0x20);  // Slave EOI
    }
    outb(PIC1_COMMAND, 0x20);      // Master EOI (دائماً)
}
