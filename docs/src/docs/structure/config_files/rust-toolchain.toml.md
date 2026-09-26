# `rust-toolchain.toml`

يُثبّت نسخة Nightly محددة تلقائياً عند أول تشغيل لضمان التكرارية لكل المطورين:

```toml
[toolchain]
channel = "nightly-2026-08-01"
components = [
    "rust-src",            # مطلوب لـ build-std
    "llvm-tools-preview",  # مطلوب لـ llvm-tools
    "rustfmt",
]
```
