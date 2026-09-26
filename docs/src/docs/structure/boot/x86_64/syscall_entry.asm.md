# نقطة دخول استدعاءات النظام `syscall_entry.asm`

هذا الملف يمثل **بوابة العبور الآمنة** بين فضاء المستخدم (Ring 3) وفضاء النواة (Ring 0) في معمارية x86_64.

---

## 🎯 لماذا نحتاج هذا الملف بلغة الـ Assembly؟

تعليمة `syscall` في معالجات x86_64 سريعة جداً مقارنة بالمقاطعات القديمة (`int 0x80`)، ولكنها تأتي مع تحدٍّ أمني خطير:  
**المعالج لا يقوم بتبديل المكدس (Stack) تلقائياً عند تنفيذ `syscall`!**

هذا يعني أنه في اللحظة الأولى لدخول النواة، يكون مؤشر المكدس `RSP` لا يزال يشير إلى **مكدس المستخدم غير الموثوق** في Ring 3. إذا حاولنا تنفيذ أي تعليمة مثل `push`، يمكن للمستخدم أن يتلاعب بذاكرة النواة أو يسبب انهيار النظام (`Stack Overflow`).

الحل هنا هو استخدام تعليمة المعالج الخاصة `swapgs` مع بنية بيانات `PerCpu` لتحميل مكدس النواة الآمن فوراً قبل لمس أي بايت في الذاكرة.

---

## 📜 الكود الكامل للملف

```nasm
global syscall_entry
extern syscall_dispatch

section .text
bits 64

syscall_entry:
    ; 1. swapgs — GS يشير الآن لـ PerCpu الخاص بالنواة
    swapgs

    ; 2. حفظ user RSP في per-CPU مؤقتاً
    mov [gs:8], rsp

    ; 3. تحميل مكدس النواة الآمن
    mov rsp, [gs:0]             ; rsp = percpu.kernel_rsp

    ; 4. حفظ سياق مسجلات المستخدم على مكدس النواة
    push rcx                    ; user RIP (المعالج حفظها تلقائياً في rcx)
    push r11                    ; user RFLAGS (المعالج حفظها تلقائياً في r11)
    push qword [gs:8]           ; user RSP
    push rbp
    push rbx
    push r12
    push r13
    push r14
    push r15

    ; 5. تحضير المعاملات لاستدعاء دالة Rust: syscall_dispatch(num, arg1, arg2, arg3)
    mov rcx, r10                ; rcx = arg4 (r10 من المستخدم لأن rcx كان فيه RIP)
    mov r10, rdx                ; حفظ مؤقت لـ rdx
    mov rdx, rsi                ; rdx = arg2
    mov rsi, rdi                ; rsi = arg1
    mov rdi, rax                ; rdi = syscall number
    mov rcx, r10                ; rcx = arg3

    ; 6. استدعاء موزع نداءات النظام في Rust
    call syscall_dispatch

    ; 7. استعادة مسجلات المستخدم
    pop r15
    pop r14
    pop r13
    pop r12
    pop rbx
    pop rbp

    ; سحب مؤقت لمسجلات العودة دون لمس RSP
    pop r10                     ; r10 = user RSP
    pop r11                     ; r11 = user RFLAGS
    pop rcx                     ; rcx = user RIP

    ; 8. التبديل النهائي لمكدس المستخدم
    mov rsp, r10

    ; 9. إعادة GS لبيانات المستخدم
    swapgs

    ; 10. العودة السريعة لـ Ring 3
    o64 sysret
```

---

## 🔍 التشريح التفصيلي للخطوات

### 1. تبديل سجل النواة `swapgs`
يقوم المعالج بتبديل القيمة المحفوظة في مسجل `GS` مع المسجل الخاص `IA32_KERNEL_GS_BASE` (العنوان `0xC0000102`). هذا يعطينا وصولاً مباشراً إلى هيكل `PerCpu` في النواة دون الحاجة لاستخدام مكدس.

### 2. الحفظ والترتيب الحرج للمسجلات
وفق اتفاقية استدعاءات `x86_64 System V`:
* المستخدم يمرر: `rax` (رقم الاستدعاء)، `rdi` (المعامل 1)، `rsi` (المعامل 2)، `rdx` (المعامل 3)، `r10` (المعامل 4).
* دالة Rust `syscall_dispatch` تتوقع المعاملات في: `rdi`, `rsi`, `rdx`, `rcx`.
* قمنا بتبديل المسجلات بترتيب عكسي لتجنب الكتابة فوق القيم قبل نقلها (Dependency Chain).

### 3. العودة بـ `sysret`
تعليمة `sysret` تستعيد تلقائياً `RIP` من `rcx` وتستعيد `RFLAGS` من `r11` وتخفض مستوى الصلاحيات من Ring 0 إلى Ring 3 في دورة ساعة واحدة فائقة السرعة.
