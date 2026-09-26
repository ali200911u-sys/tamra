; ══════════════════════════════════════════════════════════════════
; Dijlah OS — تبديل السياق (Context Switch)
;
; context_switch(old_rsp_ptr: *mut u64, new_rsp: u64,
;                new_cr3: u64, new_kstack: u64)
; rdi = old_rsp_ptr     — مكان حفظ RSP القديم
; rsi = new_rsp          — RSP العملية الجديدة
; rdx = new_cr3          — CR3 العملية الجديدة
; rcx = new_kstack       — أعلى مكدس نواة العملية الجديدة
; ══════════════════════════════════════════════════════════════════

global context_switch

section .text
bits 64

context_switch:
    ; ── حفظ سياق العملية القديمة ────────────────────────
    push rbx
    push rbp
    push r12
    push r13
    push r14
    push r15
    pushfq                      ; حفظ RFLAGS

    ; حفظ RSP الحالي
    mov [rdi], rsp

    ; ── استعادة RSP أولاً (قبل CR3!) ──────────────────
    ; 🔴 حرج: لو بدّلنا CR3 قبل RSP، المكدس القديم لن يكون مربوطاً
    ;    في جدول صفحات العملية الجديدة → Page Fault فوري!
    mov rsp, rsi                ; RSP = new_rsp (مربوط في كلا الجدولين)

    ; ── تبديل CR3 (لو مختلف — تجنب TLB flush) ─────────
    mov rax, cr3
    cmp rax, rdx
    je .same_cr3
    mov cr3, rdx
.same_cr3:

    ; ── استعادة سياق العملية الجديدة ──────────────────
    popfq                       ; استعادة RFLAGS
    pop r15
    pop r14
    pop r13
    pop r12
    pop rbp
    pop rbx

    ret                         ; القفز لعنوان العودة المحفوظ
