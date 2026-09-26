; ══════════════════════════════════════════════════════════════════
; Dijlah OS — نقطة دخول Syscall
;
; تعليمة syscall لا تبدّل المكدس تلقائياً (بعكس المقاطعات).
; لذا نستخدم swapgs للوصول لبيانات per-CPU التي تحتوي
; عنوان مكدس النواة الآمن.
;
; اتفاقية المعاملات من المستخدم:
;   rax = رقم الـ syscall
;   rdi = arg1, rsi = arg2, rdx = arg3, r10 = arg4
;   (r10 بدل rcx لأن syscall يحفظ RIP في rcx تلقائياً)
;
; اتفاقية SysV للاستدعاء الداخلي (call syscall_dispatch):
;   rdi = num, rsi = arg1, rdx = arg2, rcx = arg3
;   ملاحظة: rcx هنا آمن لأننا حفظنا RIP الأصلي على المكدس
;   بـ push rcx في الخطوة 4، فـ rcx حر للاستخدام كمعامل رابع
;   بنمط SysV القياسي.
; ══════════════════════════════════════════════════════════════════

global syscall_entry
extern syscall_dispatch

section .text
bits 64

syscall_entry:
    ; ════════════════════════════════════════════════════
    ; ⚠️ نحن على مكدس المستخدم! ممنوع لمس المكدس!
    ; SFMASK=0x200 عطّل المقاطعات (IF=0) تلقائياً
    ; ════════════════════════════════════════════════════

    ; 1. swapgs — GS يشير الآن لـ PerCpu بدل user GS
    swapgs

    ; 2. حفظ user RSP في per-CPU (مؤقت)
    mov [gs:8], rsp             ; percpu.user_rsp = rsp

    ; 3. تحميل مكدس النواة الآمن
    mov rsp, [gs:0]             ; rsp = percpu.kernel_rsp

    ; ════════════════════════════════════════════════════
    ; الآن على مكدس النواة — آمن للحفظ
    ; ════════════════════════════════════════════════════

    ; 4. حفظ السياق
    push rcx                    ; user RIP (المعالج حفظها تلقائياً)
    push r11                    ; user RFLAGS (المعالج حفظها تلقائياً)
    push qword [gs:8]           ; user RSP
    push rbp
    push rbx
    push r12
    push r13
    push r14
    push r15

    ; 5. تحضير معاملات Rust — syscall_dispatch(num, arg1, arg2, arg3)
    ;
    ; 🔴 القاعدة: ابدأ من آخر سلسلة التبعية للخلف!
    ;    المصدر:  rax=num, rdi=arg1, rsi=arg2, rdx=arg3, r10=arg4
    ;    الهدف:   rdi=num, rsi=arg1, rdx=arg2, rcx=arg3
    ;
    ;    سلسلة التبعية: rdi←rax يكتب فوق rdi
    ;                    rsi←rdi يحتاج rdi القديم
    ;                    rdx←rsi يحتاج rsi القديم
    ;    → نبدأ من النهاية (rcx/rdx) ونرجع للخلف

    mov rcx, r10                ; rcx = arg4 (r10 من المستخدم، لأن rcx مشغول بـ RIP)
    mov r10, rdx                ; r10 = arg3 مؤقت (نحفظ rdx قبل الكتابة فوقها)
    mov rdx, rsi                ; rdx = arg2 (rsi الأصلي)
    mov rsi, rdi                ; rsi = arg1 (rdi الأصلي)
    mov rdi, rax                ; rdi = syscall number
    mov rcx, r10                ; rcx = arg3 (نستعيد من r10 المؤقت)

    ; 6. استدعاء Rust dispatcher
    call syscall_dispatch

    ; rax = القيمة المرجعة للمستخدم

    ; ════════════════════════════════════════════════════
    ; 7. استعادة السياق
    ; 🔴 لا نبدّل RSP حتى ننتهي من كل عمليات السحب!
    ; ════════════════════════════════════════════════════
    pop r15
    pop r14
    pop r13
    pop r12
    pop rbx
    pop rbp

    ; 🔴 نسحب لسجلات مؤقتة — لا نلمس RSP حتى النهاية!
    pop r10                     ; r10 = user RSP (مؤقت!)
    pop r11                     ; r11 = user RFLAGS ✅ (لسه على مكدس النواة)
    pop rcx                     ; rcx = user RIP   ✅ (لسه على مكدس النواة)

    ; 8. الآن فقط نبدّل المكدس — آخر شيء!
    mov rsp, r10

    ; 9. swapgs عكسي — إعادة GS لوضع المستخدم
    swapgs

    ; 10. العودة لـ Ring 3
    o64 sysret
