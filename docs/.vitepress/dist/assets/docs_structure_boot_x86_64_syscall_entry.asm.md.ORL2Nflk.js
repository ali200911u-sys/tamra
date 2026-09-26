import{_ as a,o as n,c as p,ag as e}from"./chunks/framework.CrXGS008.js";const u=JSON.parse('{"title":"نقطة دخول استدعاءات النظام syscall_entry.asm","description":"","frontmatter":{},"headers":[],"relativePath":"docs/structure/boot/x86_64/syscall_entry.asm.md","filePath":"docs/structure/boot/x86_64/syscall_entry.asm.md"}'),l={name:"docs/structure/boot/x86_64/syscall_entry.asm.md"};function c(r,s,o,i,d,t){return n(),p("div",null,[...s[0]||(s[0]=[e(`<h1 id="نقطة-دخول-استدعاءات-النظام-syscall-entry-asm" tabindex="-1">نقطة دخول استدعاءات النظام <code>syscall_entry.asm</code> <a class="header-anchor" href="#نقطة-دخول-استدعاءات-النظام-syscall-entry-asm" aria-label="Permalink to &quot;نقطة دخول استدعاءات النظام \`syscall_entry.asm\`&quot;">​</a></h1><p>هذا الملف يمثل <strong>بوابة العبور الآمنة</strong> بين فضاء المستخدم (Ring 3) وفضاء النواة (Ring 0) في معمارية x86_64.</p><hr><h2 id="🎯-لماذا-نحتاج-هذا-الملف-بلغة-الـ-assembly؟" tabindex="-1">🎯 لماذا نحتاج هذا الملف بلغة الـ Assembly؟ <a class="header-anchor" href="#🎯-لماذا-نحتاج-هذا-الملف-بلغة-الـ-assembly؟" aria-label="Permalink to &quot;🎯 لماذا نحتاج هذا الملف بلغة الـ Assembly؟&quot;">​</a></h2><p>تعليمة <code>syscall</code> في معالجات x86_64 سريعة جداً مقارنة بالمقاطعات القديمة (<code>int 0x80</code>)، ولكنها تأتي مع تحدٍّ أمني خطير:<br><strong>المعالج لا يقوم بتبديل المكدس (Stack) تلقائياً عند تنفيذ <code>syscall</code>!</strong></p><p>هذا يعني أنه في اللحظة الأولى لدخول النواة، يكون مؤشر المكدس <code>RSP</code> لا يزال يشير إلى <strong>مكدس المستخدم غير الموثوق</strong> في Ring 3. إذا حاولنا تنفيذ أي تعليمة مثل <code>push</code>، يمكن للمستخدم أن يتلاعب بذاكرة النواة أو يسبب انهيار النظام (<code>Stack Overflow</code>).</p><p>الحل هنا هو استخدام تعليمة المعالج الخاصة <code>swapgs</code> مع بنية بيانات <code>PerCpu</code> لتحميل مكدس النواة الآمن فوراً قبل لمس أي بايت في الذاكرة.</p><hr><h2 id="📜-الكود-الكامل-للملف" tabindex="-1">📜 الكود الكامل للملف <a class="header-anchor" href="#📜-الكود-الكامل-للملف" aria-label="Permalink to &quot;📜 الكود الكامل للملف&quot;">​</a></h2><div class="language-nasm vp-adaptive-theme"><button title="Copy Code" class="copy"></button><span class="lang">nasm</span><pre class="shiki shiki-themes github-light github-dark vp-code" tabindex="0"><code><span class="line"><span>global syscall_entry</span></span>
<span class="line"><span>extern syscall_dispatch</span></span>
<span class="line"><span></span></span>
<span class="line"><span>section .text</span></span>
<span class="line"><span>bits 64</span></span>
<span class="line"><span></span></span>
<span class="line"><span>syscall_entry:</span></span>
<span class="line"><span>    ; 1. swapgs — GS يشير الآن لـ PerCpu الخاص بالنواة</span></span>
<span class="line"><span>    swapgs</span></span>
<span class="line"><span></span></span>
<span class="line"><span>    ; 2. حفظ user RSP في per-CPU مؤقتاً</span></span>
<span class="line"><span>    mov [gs:8], rsp</span></span>
<span class="line"><span></span></span>
<span class="line"><span>    ; 3. تحميل مكدس النواة الآمن</span></span>
<span class="line"><span>    mov rsp, [gs:0]             ; rsp = percpu.kernel_rsp</span></span>
<span class="line"><span></span></span>
<span class="line"><span>    ; 4. حفظ سياق مسجلات المستخدم على مكدس النواة</span></span>
<span class="line"><span>    push rcx                    ; user RIP (المعالج حفظها تلقائياً في rcx)</span></span>
<span class="line"><span>    push r11                    ; user RFLAGS (المعالج حفظها تلقائياً في r11)</span></span>
<span class="line"><span>    push qword [gs:8]           ; user RSP</span></span>
<span class="line"><span>    push rbp</span></span>
<span class="line"><span>    push rbx</span></span>
<span class="line"><span>    push r12</span></span>
<span class="line"><span>    push r13</span></span>
<span class="line"><span>    push r14</span></span>
<span class="line"><span>    push r15</span></span>
<span class="line"><span></span></span>
<span class="line"><span>    ; 5. تحضير المعاملات لاستدعاء دالة Rust: syscall_dispatch(num, arg1, arg2, arg3)</span></span>
<span class="line"><span>    mov rcx, r10                ; rcx = arg4 (r10 من المستخدم لأن rcx كان فيه RIP)</span></span>
<span class="line"><span>    mov r10, rdx                ; حفظ مؤقت لـ rdx</span></span>
<span class="line"><span>    mov rdx, rsi                ; rdx = arg2</span></span>
<span class="line"><span>    mov rsi, rdi                ; rsi = arg1</span></span>
<span class="line"><span>    mov rdi, rax                ; rdi = syscall number</span></span>
<span class="line"><span>    mov rcx, r10                ; rcx = arg3</span></span>
<span class="line"><span></span></span>
<span class="line"><span>    ; 6. استدعاء موزع نداءات النظام في Rust</span></span>
<span class="line"><span>    call syscall_dispatch</span></span>
<span class="line"><span></span></span>
<span class="line"><span>    ; 7. استعادة مسجلات المستخدم</span></span>
<span class="line"><span>    pop r15</span></span>
<span class="line"><span>    pop r14</span></span>
<span class="line"><span>    pop r13</span></span>
<span class="line"><span>    pop r12</span></span>
<span class="line"><span>    pop rbx</span></span>
<span class="line"><span>    pop rbp</span></span>
<span class="line"><span></span></span>
<span class="line"><span>    ; سحب مؤقت لمسجلات العودة دون لمس RSP</span></span>
<span class="line"><span>    pop r10                     ; r10 = user RSP</span></span>
<span class="line"><span>    pop r11                     ; r11 = user RFLAGS</span></span>
<span class="line"><span>    pop rcx                     ; rcx = user RIP</span></span>
<span class="line"><span></span></span>
<span class="line"><span>    ; 8. التبديل النهائي لمكدس المستخدم</span></span>
<span class="line"><span>    mov rsp, r10</span></span>
<span class="line"><span></span></span>
<span class="line"><span>    ; 9. إعادة GS لبيانات المستخدم</span></span>
<span class="line"><span>    swapgs</span></span>
<span class="line"><span></span></span>
<span class="line"><span>    ; 10. العودة السريعة لـ Ring 3</span></span>
<span class="line"><span>    o64 sysret</span></span></code></pre></div><hr><h2 id="🔍-التشريح-التفصيلي-للخطوات" tabindex="-1">🔍 التشريح التفصيلي للخطوات <a class="header-anchor" href="#🔍-التشريح-التفصيلي-للخطوات" aria-label="Permalink to &quot;🔍 التشريح التفصيلي للخطوات&quot;">​</a></h2><h3 id="_1-تبديل-سجل-النواة-swapgs" tabindex="-1">1. تبديل سجل النواة <code>swapgs</code> <a class="header-anchor" href="#_1-تبديل-سجل-النواة-swapgs" aria-label="Permalink to &quot;1. تبديل سجل النواة \`swapgs\`&quot;">​</a></h3><p>يقوم المعالج بتبديل القيمة المحفوظة في مسجل <code>GS</code> مع المسجل الخاص <code>IA32_KERNEL_GS_BASE</code> (العنوان <code>0xC0000102</code>). هذا يعطينا وصولاً مباشراً إلى هيكل <code>PerCpu</code> في النواة دون الحاجة لاستخدام مكدس.</p><h3 id="_2-الحفظ-والترتيب-الحرج-للمسجلات" tabindex="-1">2. الحفظ والترتيب الحرج للمسجلات <a class="header-anchor" href="#_2-الحفظ-والترتيب-الحرج-للمسجلات" aria-label="Permalink to &quot;2. الحفظ والترتيب الحرج للمسجلات&quot;">​</a></h3><p>وفق اتفاقية استدعاءات <code>x86_64 System V</code>:</p><ul><li>المستخدم يمرر: <code>rax</code> (رقم الاستدعاء)، <code>rdi</code> (المعامل 1)، <code>rsi</code> (المعامل 2)، <code>rdx</code> (المعامل 3)، <code>r10</code> (المعامل 4).</li><li>دالة Rust <code>syscall_dispatch</code> تتوقع المعاملات في: <code>rdi</code>, <code>rsi</code>, <code>rdx</code>, <code>rcx</code>.</li><li>قمنا بتبديل المسجلات بترتيب عكسي لتجنب الكتابة فوق القيم قبل نقلها (Dependency Chain).</li></ul><h3 id="_3-العودة-بـ-sysret" tabindex="-1">3. العودة بـ <code>sysret</code> <a class="header-anchor" href="#_3-العودة-بـ-sysret" aria-label="Permalink to &quot;3. العودة بـ \`sysret\`&quot;">​</a></h3><p>تعليمة <code>sysret</code> تستعيد تلقائياً <code>RIP</code> من <code>rcx</code> وتستعيد <code>RFLAGS</code> من <code>r11</code> وتخفض مستوى الصلاحيات من Ring 0 إلى Ring 3 في دورة ساعة واحدة فائقة السرعة.</p>`,19)])])}const _=a(l,[["render",c]]);export{u as __pageData,_ as default};
