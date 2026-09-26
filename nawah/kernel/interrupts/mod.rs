use x86_64::structures::idt::{InterruptDescriptorTable, InterruptStackFrame};
use lazy_static::lazy_static;
use crate::hal::{TextOutput, Color};
use crate::arch::x86_64::VgaTextOutput;

/// Vector numbers بعد PIC remap
const TIMER_VECTOR: u8 = 0x20; // IRQ0

lazy_static! {
    static ref IDT: InterruptDescriptorTable = {
        let mut idt = InterruptDescriptorTable::new();
        idt.breakpoint.set_handler_fn(breakpoint_handler);
        idt.double_fault.set_handler_fn(double_fault_handler);
        idt.general_protection_fault.set_handler_fn(gpf_handler);
        idt.page_fault.set_handler_fn(page_fault_handler);

        // Timer interrupt (IRQ0 → vector 0x20 بعد PIC remap)
        idt[TIMER_VECTOR].set_handler_fn(timer_handler);

        idt
    };
}

pub fn init() {
    IDT.load();
}

// ── معالجات الأخطاء ──────────────────────────────────────────────

extern "x86-interrupt" fn breakpoint_handler(_stack_frame: InterruptStackFrame) {
    let mut out = VgaTextOutput;
    out.write_colored("\n[EXCEPTION: BREAKPOINT]\n", Color::White, Color::Red);
}

extern "x86-interrupt" fn double_fault_handler(_stack_frame: InterruptStackFrame, _error_code: u64) -> ! {
    let mut out = VgaTextOutput;
    out.write_colored("\n[EXCEPTION: DOUBLE FAULT]\n", Color::White, Color::Red);
    loop { x86_64::instructions::hlt(); }
}

extern "x86-interrupt" fn gpf_handler(_stack_frame: InterruptStackFrame, _error_code: u64) {
    let mut out = VgaTextOutput;
    out.write_colored("\n[EXCEPTION: GENERAL PROTECTION FAULT]\n", Color::White, Color::Red);
    loop { x86_64::instructions::hlt(); }
}

use x86_64::structures::idt::PageFaultErrorCode;
extern "x86-interrupt" fn page_fault_handler(_stack_frame: InterruptStackFrame, _error_code: PageFaultErrorCode) {
    let mut out = VgaTextOutput;
    out.write_colored("\n[EXCEPTION: PAGE FAULT]\n", Color::White, Color::Red);
    loop { x86_64::instructions::hlt(); }
}

// ── معالج التايمر (IRQ0) ──────────────────────────────────────────

extern "x86-interrupt" fn timer_handler(_stack_frame: InterruptStackFrame) {
    unsafe { crate::sched::tick(); }

    // 🔴 EOI — بدونه الـ PIC يتجمد بعد أول IRQ!
    unsafe {
        crate::arch::x86_64::pic::send_eoi(0);
    }
}
