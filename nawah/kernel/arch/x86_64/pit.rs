/// # مؤقت الفاصل الزمني القابل للبرمجة (PIT 8254)
///
/// نكوّن Channel 0 لإرسال IRQ0 كل ~10ms (~100 Hz).
/// هذا يُستخدم لتشغيل الـ scheduler (preemptive multitasking).

const PIT_CHANNEL0: u16 = 0x40;
const PIT_COMMAND: u16  = 0x43;

/// التردد الأساسي للـ PIT بالهرتز
const PIT_FREQUENCY: u32 = 1_193_182;

/// التردد المطلوب (مقاطعة كل ~10ms)
const TARGET_HZ: u32 = 100;

/// كتابة byte لـ I/O port
unsafe fn outb(port: u16, val: u8) {
    core::arch::asm!("out dx, al", in("dx") port, in("al") val, options(nostack, preserves_flags));
}

/// تهيئة PIT Channel 0 بتردد ~100 Hz
pub unsafe fn init() {
    let divisor: u16 = (PIT_FREQUENCY / TARGET_HZ) as u16; // 11931

    // Channel 0, Access lobyte/hibyte, Mode 3 (square wave)
    outb(PIT_COMMAND, 0x36);
    outb(PIT_CHANNEL0, (divisor & 0xFF) as u8);       // Low byte
    outb(PIT_CHANNEL0, ((divisor >> 8) & 0xFF) as u8); // High byte
}
