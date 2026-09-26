# `tools/build.sh`

كيف نحول كود Rust و Assembly إلى نظام تشغيل حقيقي (ملف ISO) قابل للإقلاع؟ هذا السكربت هو مهندس البناء الذي ينظم هذه العملية المعقدة المكونة من 4 خطوات:

---

## 1. بناء نواة Rust (`cargo build`)
```bash
cargo build -Z json-target-spec
```
نطلب من `cargo` بناء الكود الخاص بنا، ولكن نستخدم `-Z json-target-spec` لنجبره على استخدام تعريفات الـ Bare Metal الموجودة في ملف `x86_64-qos-kernel.json` بدلاً من البناء لنظام Linux العادي. 
النتيجة هنا هي مكتبة ثابتة تُدعى `libqos-kernel.a`.

## 2. تجميع الـ Assembly (`nasm`)
```bash
nasm -f elf64 boot/x86_64/multiboot_header.asm -o "$BUILD_DIR/multiboot_header.o"
nasm -f elf64 boot/x86_64/start.asm            -o "$BUILD_DIR/start.o"
nasm -f elf64 boot/x86_64/long_mode_start.asm  -o "$BUILD_DIR/long_mode_start.o"
```
أداة `nasm` تقوم بترجمة أكواد مرحلة الإقلاع التي كتبناها إلى ملفات كائنية (`.o`). استخدمنا صيغة `elf64` لتتوافق مع بيئة الـ 64-bit.

## 3. ربط الجميع معاً (Linking `ld.lld`)
```bash
ld.lld \
    -T boot/linker.ld \
    "$BUILD_DIR/multiboot_header.o" \
    "$BUILD_DIR/start.o" \
    "$BUILD_DIR/long_mode_start.o" \
    "$BUILD_DIR/libqos-kernel.a" \
    -o "$BUILD_DIR/qos-kernel.elf"
```
هذه هي اللحظة الحاسمة! نستخدم رابط LLVM (`ld.lld`) لدمج مكتبة الـ Rust (`libqos-kernel.a`) مع ملفات الـ Assembly الثلاثة، ونخبره أن يتبع الخريطة التي رسمناها في `boot/linker.ld`.
النتيجة هي ملف `qos-kernel.elf`، وهو نظام التشغيل المكتمل.

## 4. صناعة قرص الإقلاع (`grub-mkrescue`)
```bash
grub-mkrescue -o "$BUILD_DIR/qos-kernel.iso" "$BUILD_DIR/iso"
```
أخيراً، محاكي QEMU (أو جهازك الحقيقي) يحتاج إلى قرص إقلاع CD-ROM. أداة `grub-mkrescue` تأخذ الـ `qos-kernel.elf` وتغلفه داخل ملف ISO يحتوي على محمل الإقلاع GRUB جاهزاً للعمل.
