# مرحلة الإقلاع (Boot)

## المسار الكامل

```
BIOS
 └─▶ GRUB2 (Multiboot2)
      └─▶ _start @ start.asm (32-bit Protected Mode)
           ├─ فحص CPUID
           ├─ فحص Long Mode
           ├─ تفعيل SSE
           ├─ بناء Page Tables (Identity Map 0–2GB)
           ├─ تفعيل PAE + Long Mode EFER + Paging
           └─▶ long_mode_start @ long_mode_start.asm (64-bit)
                └─▶ kernel_main() @ Rust
```

## لماذا لا يمكن تجريد هذه المرحلة؟

الإقلاع يعتمد كلياً على بروتوكول المنصة:
- **x86_64**: BIOS ← GRUB ← Multiboot2 ← 32-bit PM ← Long Mode
- **ARM64**: UEFI ← Bootloader ← EL1 ← MMU Setup

لكل معمارية بروتوكول مختلف تماماً، لذلك كود الإقلاع **بالتعريف** غير قابل للتجريد وهو دائماً في `boot/x86_64/` منفصلاً عن الـ core.

## إعداد Page Tables

نستخدم **Huge Pages** بحجم 2MB لتبسيط الإعداد في المرحلة الأولى:

```nasm
; ربط p3 بـ p2 (Identity map لأول 1GB)
mov eax, p2_table
or eax, 0b11          ; Present + Writable
mov [p3_table], eax

; ملء جدول p2: كل مدخل = index * 2MB | HugePage | Present | Writable
mov ecx, 0
.loop:
    mov eax, 0x200000
    mul ecx
    or eax, 0b10000011   ; Present + Writable + HugePage
    mov [p2_table + ecx * 8], eax
    inc ecx
    cmp ecx, 512
    jne .loop
```

## الانتقال إلى 64-bit

```nasm
; تحميل GDT الجديد (64-bit code segment)
lgdt [gdt64.pointer]
; القفز عبر far jump لتحديث CS
jmp gdt64.code:long_mode_start
```

::: warning ملاحظة مهمة
الانتقال من 32-bit إلى 64-bit يتطلب **far jump** لتحميل CS من الـ GDT الجديد. أمر `jmp` عادي لن يعمل.
:::
