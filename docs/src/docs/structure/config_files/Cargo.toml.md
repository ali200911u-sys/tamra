# `Cargo.toml`

هذا الملف يعرفه كل مبرمج Rust، ولكن في عالم الـ Bare Metal، هناك بعض التعديلات المصيرية:

```toml
[lib]
name = "qos-kernel"
path = "kernel/core/lib.rs"
crate-type = ["staticlib"]
```
لماذا `staticlib`؟ في العادة، Rust ينتج ملفات `.rlib` التي يفهمها Cargo فقط. ولكننا نحتاج لربط كود Rust مع كود Assembly باستخدام أداة خارجية (`ld`). لذلك نطلب من Rust إخراج مكتبة كلاسيكية من نوع `.a` (Static Library) وهي لغة يفهمها الجميع.

```toml
[profile.dev]
panic = "abort"

[profile.release]
panic = "abort"
```
لماذا نمنع הـ Unwinding؟ في لغة Rust العادية، عندما يحدث انهيار (`panic`)، يقوم البرنامج بـ "Unwinding" أي العودة خطوة بخطوة للوراء وتنظيف الذاكرة المكدسة وإغلاق الملفات. 
هذه العملية معقدة جداً وتتطلب نظام تشغيل ومكتبة `std`. نحن لا نملك أياً منها! لذلك نختار `abort`، أي توقف فوراً ولا تفعل أي شيء.
