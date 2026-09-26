# إعداد البيئة (المرحلة 0)

## المتطلبات

```bash
# أدوات البناء
sudo apt install -y nasm lld xorriso grub-pc-bin grub-common qemu-system-x86

# Rust Nightly (يتم تثبيته تلقائياً من rust-toolchain.toml)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

## هيكل ملفات الإعداد

### `rust-toolchain.toml`
يثبّت إصدار نايتلي محدد لضمان إعادة الإنتاجية:
```toml
[toolchain]
channel = "nightly-2026-08-01"
components = ["rust-src", "llvm-tools-preview"]
```

### `.cargo/config.toml`
يمرر أوامر البناء تلقائياً لكل `cargo build`:
```toml
[build]
target = "x86_64-qos-kernel.json"

[unstable]
build-std = ["core", "compiler_builtins"]
build-std-features = ["compiler-builtins-mem"]
```

### `x86_64-qos-kernel.json`
يعرّف هدف البناء المخصص (bare-metal x86_64):
```json
{
  "llvm-target": "x86_64-unknown-none",
  "os": "none",
  "panic-strategy": "abort",
  "disable-redzone": true,
  "relocation-model": "static"
}
```

::: info لماذا disable-redzone؟
الـ Red Zone (128 بايت أسفل RSP) تُستخدم من المصرّف كتحسين. لكن في kernel، أي interrupt يمكن أن يكتب فوقها ويفسد الـ stack بصمت. تعطيلها إلزامي.
:::

## أوامر البناء

```bash
# البناء الكامل + ISO
make build

# التشغيل على QEMU
make run

# التصحيح مع GDB
make debug

# التنظيف
make clean
```
