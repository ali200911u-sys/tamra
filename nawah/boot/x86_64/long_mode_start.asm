global long_mode_start
extern kernel_main
extern mb2_ptr_save

section .boot.text
bits 64

long_mode_start:
    mov ax, 0
    mov ss, ax
    mov ds, ax
    mov es, ax
    mov fs, ax
    mov gs, ax

    ; نقرأ مؤشر Multiboot2 من الذاكرة (لأن cpuid مسح rbx)
    ; وهذا يتبع System V AMD64 ABI: أول argument = rdi
    mov rdi, [rel mb2_ptr_save]

    call kernel_main

.hang:
    cli
    hlt
    jmp .hang
