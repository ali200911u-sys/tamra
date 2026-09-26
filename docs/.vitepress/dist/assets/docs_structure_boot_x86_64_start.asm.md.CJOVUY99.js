import{_ as a,o as n,c as p,ag as e}from"./chunks/framework.CrXGS008.js";const g=JSON.parse('{"title":"boot/x86_64/start.asm","description":"","frontmatter":{},"headers":[],"relativePath":"docs/structure/boot/x86_64/start.asm.md","filePath":"docs/structure/boot/x86_64/start.asm.md"}'),t={name:"docs/structure/boot/x86_64/start.asm.md"};function l(o,s,c,i,r,d){return n(),p("div",null,[...s[0]||(s[0]=[e(`<h1 id="boot-x86-64-start-asm" tabindex="-1"><code>boot/x86_64/start.asm</code> <a class="header-anchor" href="#boot-x86-64-start-asm" aria-label="Permalink to &quot;\`boot/x86_64/start.asm\`&quot;">​</a></h1><p>هذا الملف هو <strong>نقطة الدخول الحقيقية</strong> (<code>_start</code>) التي يقفز إليها GRUB بعد أن يقرأ ترويسة Multiboot2.</p><p>عندما يبدأ هذا الكود بالعمل، نكون في حالة <strong>32-bit Protected Mode</strong>، والوضع يكون بدائياً جداً: لا يوجد لدينا مكدس (Stack)، ولا يوجد مفهوم للذاكرة الافتراضية (Paging)، ومعالجنا لم يتحول بعد إلى 64-bit.</p><p>وظيفة هذا الملف هي <strong>تجهيز المسرح</strong> لكي تستطيع لغة Rust العمل في وضع 64-bit بأمان.</p><hr><h2 id="_1-تجهيز-الـ-stack-وتصفير-الـ-bss" tabindex="-1">1. تجهيز الـ Stack وتصفير الـ BSS <a class="header-anchor" href="#_1-تجهيز-الـ-stack-وتصفير-الـ-bss" aria-label="Permalink to &quot;1. تجهيز الـ Stack وتصفير الـ BSS&quot;">​</a></h2><p>لغة Rust (أو C) لا تستطيع العمل بدون مكدس للذاكرة (Stack). لذلك، أول أمر نفعله هو وضع عنوان مكدس مؤقت في مسجل <code>esp</code>. بعد ذلك، نقوم بتصفير قسم الـ <code>.bss</code>. كما تذكر من ملف الـ Linker، قسم BSS يحتوي على المتغيرات الفارغة، ويجب علينا أن نملأها بالأصفار يدوياً.</p><div class="language-nasm vp-adaptive-theme"><button title="Copy Code" class="copy"></button><span class="lang">nasm</span><pre class="shiki shiki-themes github-light github-dark vp-code" tabindex="0"><code><span class="line"><span>global _start</span></span>
<span class="line"><span>_start:</span></span>
<span class="line"><span>    mov esp, stack_top   ; تعيين قمة المكدس</span></span>
<span class="line"><span></span></span>
<span class="line"><span>    ; تصفير قسم BSS بالكامل</span></span>
<span class="line"><span>    mov edi, _bss_start</span></span>
<span class="line"><span>    mov ecx, _bss_end</span></span>
<span class="line"><span>    sub ecx, _bss_start</span></span>
<span class="line"><span>    shr ecx, 2           ; قسمة على 4 لأننا نكتب 4 بايت في كل مرة</span></span>
<span class="line"><span>    xor eax, eax         ; eax = 0</span></span>
<span class="line"><span>    rep stosd            ; اكتب قيمة eax في عنوان edi بعدد مرات ecx</span></span></code></pre></div><hr><h2 id="_2-الفحوصات-الأمنية-checks" tabindex="-1">2. الفحوصات الأمنية (Checks) <a class="header-anchor" href="#_2-الفحوصات-الأمنية-checks" aria-label="Permalink to &quot;2. الفحوصات الأمنية (Checks)&quot;">​</a></h2><p>لا يمكننا القفز للعمل بـ 64-bit مباشرة إلا إذا كان المعالج يدعم ذلك! نقوم هنا بثلاث فحوصات (تم وضع أكوادها في ملفات مساعدة):</p><ol><li><strong><code>check_cpuid</code></strong>: التأكد من أن المعالج يدعم تعليمة CPUID التي تسأل المعالج عن قدراته.</li><li><strong><code>check_long_mode</code></strong>: سؤال المعالج: &quot;هل أنت معالج 64-bit؟&quot;. إذا كان الجواب لا، نطبع رسالة خطأ ونتوقف.</li><li><strong><code>enable_sse</code></strong>: تفعيل ميزة SSE (Streaming SIMD Extensions). لغة Rust تعتمد بشكل كبير على مسجلات SSE لتسريع العمليات الرياضية (حتى لو لم نكتب أرقام عشرية). إذا لم نفعلها، سينهار النظام (Crash).</li></ol><hr><h2 id="_3-إعداد-جداول-الذاكرة-الافتراضية-page-tables" tabindex="-1">3. إعداد جداول الذاكرة الافتراضية (Page Tables) <a class="header-anchor" href="#_3-إعداد-جداول-الذاكرة-الافتراضية-page-tables" aria-label="Permalink to &quot;3. إعداد جداول الذاكرة الافتراضية (Page Tables)&quot;">​</a></h2><p>في وضع 64-bit، <strong>تُجبرنا معمارية x86_64 على استخدام الذاكرة الافتراضية (Paging)</strong>. لا يمكننا الوصول للذاكرة الفعلية (Physical RAM) مباشرة.</p><p>يتكون نظام Paging من 4 مستويات من الجداول (P4, P3, P2, P1). لتبسيط الأمور في البداية، نقوم بعمل خدعة تُسمى <strong>Huge Pages (2MB)</strong>: نحن نقوم بربط أول 1 جيجابايت من الذاكرة الافتراضية بأول 1 جيجابايت من الذاكرة الفعلية بشكل متطابق (Identity Mapping)، باستخدام جداول P4 و P3 و P2 فقط.</p><div class="language-nasm vp-adaptive-theme"><button title="Copy Code" class="copy"></button><span class="lang">nasm</span><pre class="shiki shiki-themes github-light github-dark vp-code" tabindex="0"><code><span class="line"><span>setup_page_tables:</span></span>
<span class="line"><span>    ; ربط الجدول الأول (P4) بالثاني (P3)</span></span>
<span class="line"><span>    mov eax, p3_table</span></span>
<span class="line"><span>    or eax, 0b11            ; إضافة صلاحيات: موجود (Present) وقابل للكتابة (Writable)</span></span>
<span class="line"><span>    mov [p4_table], eax</span></span>
<span class="line"><span></span></span>
<span class="line"><span>    ; ربط الجدول الثاني (P3) بالثالث (P2)</span></span>
<span class="line"><span>    mov eax, p2_table</span></span>
<span class="line"><span>    or eax, 0b11</span></span>
<span class="line"><span>    mov [p3_table], eax</span></span>
<span class="line"><span></span></span>
<span class="line"><span>    ; ملء جدول P2 (512 مدخل، كل مدخل يغطي 2 ميجابايت = 1 جيجابايت إجمالاً)</span></span>
<span class="line"><span>    mov ecx, 0</span></span>
<span class="line"><span>.loop:</span></span>
<span class="line"><span>    mov eax, 0x200000       ; 2 ميجابايت</span></span>
<span class="line"><span>    mul ecx</span></span>
<span class="line"><span>    or eax, 0b10000011      ; إضافة صلاحيات: Huge Page (حجم كبير)</span></span>
<span class="line"><span>    mov [p2_table + ecx * 8], eax</span></span>
<span class="line"><span>    inc ecx</span></span>
<span class="line"><span>    cmp ecx, 512</span></span>
<span class="line"><span>    jne .loop</span></span>
<span class="line"><span>    ret</span></span></code></pre></div><hr><h2 id="_4-الانتقال-إلى-64-bit-long-mode" tabindex="-1">4. الانتقال إلى 64-bit (Long Mode) <a class="header-anchor" href="#_4-الانتقال-إلى-64-bit-long-mode" aria-label="Permalink to &quot;4. الانتقال إلى 64-bit (Long Mode)&quot;">​</a></h2><p>الآن بعد أن أعددنا جداول الذاكرة، نأمر المعالج بتفعيلها، ثم نفعل خيار Long Mode، وأخيراً نفعل الـ Paging فعلياً:</p><div class="language-nasm vp-adaptive-theme"><button title="Copy Code" class="copy"></button><span class="lang">nasm</span><pre class="shiki shiki-themes github-light github-dark vp-code" tabindex="0"><code><span class="line"><span>enable_paging:</span></span>
<span class="line"><span>    ; 1. تمرير عنوان جدول P4 إلى مسجل CR3</span></span>
<span class="line"><span>    mov eax, p4_table</span></span>
<span class="line"><span>    mov cr3, eax</span></span>
<span class="line"><span></span></span>
<span class="line"><span>    ; 2. تفعيل PAE (Physical Address Extension) في CR4</span></span>
<span class="line"><span>    mov eax, cr4</span></span>
<span class="line"><span>    or eax, 1 &lt;&lt; 5</span></span>
<span class="line"><span>    mov cr4, eax</span></span>
<span class="line"><span></span></span>
<span class="line"><span>    ; 3. تفعيل Long Mode في مسجل EFER السري المسمى MSR</span></span>
<span class="line"><span>    mov ecx, 0xC0000080</span></span>
<span class="line"><span>    rdmsr</span></span>
<span class="line"><span>    or eax, 1 &lt;&lt; 8</span></span>
<span class="line"><span>    wrmsr</span></span>
<span class="line"><span></span></span>
<span class="line"><span>    ; 4. تفعيل Paging نهائياً في CR0</span></span>
<span class="line"><span>    mov eax, cr0</span></span>
<span class="line"><span>    or eax, 1 &lt;&lt; 31</span></span>
<span class="line"><span>    mov cr0, eax</span></span>
<span class="line"><span>    ret</span></span></code></pre></div><p>الآن أصبحنا رسمياً في وضع 64-bit (تحديداً وضع التوافق). لكي ننتقل للوضع النقي، نقوم بتحميل <strong>GDT (جدول الوصف العالمي)</strong> خاص بـ 64-bit، ونقوم بتنفيذ &quot;قفزة بعيدة&quot; (Far Jump) إلى الملف التالي <code>long_mode_start</code>.</p>`,22)])])}const h=a(t,[["render",l]]);export{g as __pageData,h as default};
