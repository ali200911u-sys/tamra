global _start
global mb2_ptr_save
extern long_mode_start
extern _bss_start
extern _bss_end

section .boot.text
bits 32

_start:
    mov esp, stack_top

    mov esi, eax        ; حفظ multiboot magic في esi
    mov edx, ebx        ; حفظ multiboot ptr في edx

    ; تصفير قسم BSS
    mov edi, _bss_start
    mov ecx, _bss_end
    sub ecx, edi
    shr ecx, 2
    xor eax, eax
    rep stosd
    mov ebx, edx        ; استعادة multiboot ptr إلى ebx
    mov eax, esi        ; استعادة magic إلى eax

    ; ⚠️ تنبيه حرج: cpuid في check_long_mode سيمسح EBX!
    ; لذا نحفظ المؤشر في الذاكرة الآن قبل أي استدعاء
    mov [mb2_ptr_save], ebx

    cmp eax, 0x36d76289
    jne .no_multiboot
    jmp .multiboot_ok

.no_multiboot:
    mov dword [0xb8000], 0x4f524f45
    mov dword [0xb8004], 0x4f4f4f52
    hlt

.multiboot_ok:
    call check_cpuid
    call check_long_mode
    call enable_sse
    call setup_page_tables
    call enable_paging

    lgdt [gdt64.pointer]
    jmp gdt64.code:long_mode_start


check_cpuid:
    ; اختبار دعم تعليمة CPUID عبر محاولة قلب bit 21 في EFLAGS
    pushfd              ; دفع EFLAGS الحالية على المكدس
    pop eax             ; قراءة EFLAGS في eax ← هذا هو الصحيح!
    mov ecx, eax        ; حفظ النسخة الأصلية
    xor eax, 1 << 21   ; قلب bit 21 (CPUID flag)
    push eax            ; دفع القيمة المعدلة
    popfd               ; تحميلها كـ EFLAGS
    pushfd              ; قراءة EFLAGS الحالية مرة أخرى
    pop eax             ; هل تغيرت فعلاً؟
    push ecx            ; استعادة EFLAGS الأصلية
    popfd
    cmp eax, ecx        ; إذا تساوت = لا يدعم CPUID
    je .no_cpuid
    ret
.no_cpuid:
    mov al, "1"
    jmp error

check_long_mode:
    mov eax, 0x80000000
    cpuid
    cmp eax, 0x80000001
    jb .no_long_mode
    mov eax, 0x80000001
    cpuid
    test edx, 1 << 29
    jz .no_long_mode
    ret
.no_long_mode:
    mov al, "2"
    jmp error

enable_sse:
    mov eax, 0x1
    cpuid
    test edx, 1<<25
    jz .no_sse

    mov eax, cr0
    and ax, 0xFFFB      ; Clear coprocessor emulation CR0.EM
    or ax, 0x2          ; Set coprocessor monitoring  CR0.MP
    mov cr0, eax

    mov eax, cr4
    or ax, 3 << 9       ; Set CR4.OSFXSR and CR4.OSXMMEXCPT
    mov cr4, eax
    ret
.no_sse:
    mov al, "S"
    jmp error

setup_page_tables:
    mov eax, p3_table
    or eax, 0b11
    mov [p4_table], eax

    mov eax, p2_table
    or eax, 0b11
    mov [p3_table], eax

    mov eax, p2_table_2
    or eax, 0b11
    mov [p3_table + 8], eax

    mov ecx, 0
.map_p2_table_loop:
    mov eax, 0x200000
    mul ecx
    or eax, 0b10000011
    mov [p2_table + ecx * 8], eax
    inc ecx
    cmp ecx, 512
    jne .map_p2_table_loop

    mov ecx, 0
.map_p2_table_2_loop:
    mov eax, 0x200000
    mul ecx
    add eax, 0x40000000
    or eax, 0b10000011
    mov [p2_table_2 + ecx * 8], eax
    inc ecx
    cmp ecx, 512
    jne .map_p2_table_2_loop

    ret

enable_paging:
    mov eax, p4_table
    mov cr3, eax

    mov eax, cr4
    or eax, 1 << 5
    mov cr4, eax

    mov ecx, 0xC0000080
    rdmsr
    or eax, 1 << 8
    wrmsr

    mov eax, cr0
    or eax, 1 << 31
    mov cr0, eax

    ret

section .rodata
gdt64:
    dq 0
.code: equ $ - gdt64
    dq (1 << 43) | (1 << 44) | (1 << 47) | (1 << 53)
.pointer:
    dw $ - gdt64 - 1
    dq gdt64

error:
    mov dword [0xb8000], 0x4f524f45
    mov dword [0xb8004], 0x4f3a4f52
    mov byte  [0xb8008], al
    mov byte  [0xb8009], 0x4f
    hlt

section .bss
align 4096
p4_table:   resb 4096
p3_table:   resb 4096
p2_table:   resb 4096
p2_table_2: resb 4096

stack_bottom:
    resb 64 * 1024
stack_top:

; مكان آمن لحفظ مؤشر Multiboot2 - بعيد عن جداول الصفحات
mb2_ptr_save: resq 1
