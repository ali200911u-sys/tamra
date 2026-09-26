# Milestone: init_server — Phase 1 (PID 1 Service Manager)
**Date:** 2026-09-20 13:17:00 +03:00

## الهدف
تنفيذ خادم init (PID 1) — مدير خدمات نواة دجلة — مع دورة كاملة من البناء والتحقق.

## الملفات المُنجزة

### nawah_api/src/lib.rs
- إضافة `SYS_SPAWN = 5` و`spawn(elf_data) -> Result<u64, u64>`
- التوثيق الكامل: EPERM، TODO Capability Token

### nawah/kernel/ipc/mod.rs
- معالجة `SYS_SPAWN` (case 5) في `syscall_dispatch`
- فحص `caller_pid == 1` → EPERM (u64::MAX-2) لأي عملية أخرى
- استدعاء `spawn_from_elf` + `kernel_grant_port_pair` تلقائياً

### nawah/kernel/sched/mod.rs
- إضافة `kernel_grant_port_pair(slot_a, slot_b)`:
  - Port 0 في الخدمة الجديدة محجوز لـ init
  - init تحصل على أول منفذ فارغ للخدمة الجديدة

### nawah/kernel/core/lib.rs
- `include_bytes!` لـ `services/init/target/x86_64-nawah-user/release/init`
- استدعاء `sched::spawn_from_elf(INIT_ELF)` في kernel_main

### nawah/tools/build.sh
- مرحلة [1/5]: بناء services/init --release
- مرحلة [2/5]: بناء kernel (يضم init.elf)
- مراحل [3-5]: ASM + Link + ISO

### services/init/
- `Cargo.toml`: nawah_api dependency، profile.release مع opt-level="s"
- `.cargo/config.toml`: target x86_64-nawah-user.json + linker.ld + build-std
- `src/protocol.rs`: ServiceMsg (256 بايت)، MSG_REGISTER/LOOKUP/SPAWN/ACK/NAK
- `src/registry.rs`: ServiceRegistry (16 خدمة)، lookup() بمطابقة كاملة (exact match)
- `src/main.rs`: حلقة الرسائل + Smoke Test داخلي

## نتائج البناء ✅
```
init.elf:  11K  — ELF64 statically linked, x86-64
nawah.elf: 6.4M — ELF64 statically linked (يحتوي init.elf)
nawah.iso: 28M  — bootable ISO (GRUB Multiboot2)
```

## تحقق من المحتوى (strings)
النصوص الخمسة المتوقعة موجودة في nawah.elf:
```
[kernel] init spawned
[init] Dijlah OS — Service Manager (PID 1) Active
[init] Service registry initialized (0/16)
[init] self-test OK: registered test_svc
[init] self-test OK: lookup test_svc found
```

## الديون التقنية المتعمدة (Phase 2)
- `MSG_ACK`/`MSG_NAK` لا تُرسل → SYS_RECV لا يُعيد sender_pid لـ Ring 3
- اختبار EPERM مؤجل للمرحلة الثانية
- Capability Token حقيقي بدلاً من `pid == 1`

## الخطوة التالية — Phase 2
- تعديل SYS_RECV لإعادة sender_pid لفضاء المستخدم
- roundtrip IPC كامل (register → ACK)
- خدمات حقيقية: vfs_server، display_server، input_server
