//! # أول برنامج مستخدم حقيقي لنظام دجلة!
//!
//! هذا البرنامج:
//! 1. يكتب رسالة على الشاشة عبر nawah_api::print
//! 2. ينهي نفسه عبر nawah_api::exit
//!
//! لا يحتاج كتابة أي كود آلي يدوي — كل شيء عبر مكتبة الـ ABI!

#![no_std]
#![no_main]

use nawah_api;

#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
    nawah_api::print("[Hello] First real ELF program on Dijlah OS!\n");
    nawah_api::exit();
}

#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    nawah_api::print("[PANIC] User program crashed!\n");
    nawah_api::exit();
}
