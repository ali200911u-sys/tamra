# أول برنامج مستخدم حقيقي `hello/main.rs`

ملف `user/hello/src/main.rs` يمثل **أول برنامج تطبيقي مستقل** يتم تجميعه وتشغيله بنجاح فوق نواة QOS في فضاء المستخدم (Ring 3).

---

## 📜 الكود الكامل للتطبيق

```rust
#![no_std]
#![no_main]

use qos_api;

#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
    qos_api::print("[Hello] First real ELF program on QOS!\n");
    qos_api::exit();
}

#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    qos_api::print("[PANIC] User program crashed!\n");
    qos_api::exit();
}
```

---

## 🔍 كيف يُبنى ويُشغّل هذا البرنامج؟

1. **الاعتماد على `qos_api` فقط:** التطبيق لا يعرف أي شيء عن كود النواة؛ هو يستدعي فقط الدوال المعيارية `qos_api::print` و `qos_api::exit`.
2. **ملف الربط `user/linker.ld`:** يحدد عنوان بداية تنفيذ كود المستخدم عند `0x80010000`.
3. **التجميع القياسي بـ `cargo build`:** ينتج ملف تنفيذي قياسي بصيغة ELF64 (`hello.elf`).
4. **التحميل والتشغيل في النواة:** يقرأ محمل النواة `elf::parse_elf64` الملف، ويحجز له صفحات خاصة، ويضبط مسجل `CR3`، وينفذه في Ring 3 بأمان مطلق.
