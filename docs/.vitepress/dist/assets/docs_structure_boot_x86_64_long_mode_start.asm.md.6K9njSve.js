import{_ as a,o as n,c as p,ag as e}from"./chunks/framework.CrXGS008.js";const _=JSON.parse('{"title":"boot/x86_64/long_mode_start.asm","description":"","frontmatter":{},"headers":[],"relativePath":"docs/structure/boot/x86_64/long_mode_start.asm.md","filePath":"docs/structure/boot/x86_64/long_mode_start.asm.md"}'),t={name:"docs/structure/boot/x86_64/long_mode_start.asm.md"};function l(o,s,c,i,r,d){return n(),p("div",null,[...s[0]||(s[0]=[e(`<h1 id="boot-x86-64-long-mode-start-asm" tabindex="-1"><code>boot/x86_64/long_mode_start.asm</code> <a class="header-anchor" href="#boot-x86-64-long-mode-start-asm" aria-label="Permalink to &quot;\`boot/x86_64/long_mode_start.asm\`&quot;">​</a></h1><p>هنا نصل أخيراً إلى القمة. هذا هو <strong>أول كود يُنفّذ في المعالج كـ 64-bit نقي</strong>. لقد غادرنا عالم 32-bit المزعج خلفنا.</p><hr><h2 id="تصفير-المسجلات-و-استدعاء-rust" tabindex="-1">تصفير المسجلات و استدعاء Rust <a class="header-anchor" href="#تصفير-المسجلات-و-استدعاء-rust" aria-label="Permalink to &quot;تصفير المسجلات و استدعاء Rust&quot;">​</a></h2><p>في عالم 32-bit، كانت المسجلات المقطعية (Segment Registers مثل <code>DS</code> و <code>SS</code>) ذات أهمية كبرى. أما في 64-bit، فقد قررت إنتل و AMD التخلص منها تقريباً لتبسيط الأمور.</p><p>ولكن لتجنب أي سلوك غير متوقع من المعالج (أو بقايا أرقام قديمة)، من أفضل الممارسات أن نقوم بتصفير جميع هذه المسجلات.</p><div class="language-nasm vp-adaptive-theme"><button title="Copy Code" class="copy"></button><span class="lang">nasm</span><pre class="shiki shiki-themes github-light github-dark vp-code" tabindex="0"><code><span class="line"><span>global long_mode_start</span></span>
<span class="line"><span>extern kernel_main         ; نستورد الدالة الرئيسية المكتوبة في Rust</span></span>
<span class="line"><span></span></span>
<span class="line"><span>section .text</span></span>
<span class="line"><span>bits 64                    ; أمر للمجمّع (Assembler) بتوليد تعليمات 64-bit من الآن فصاعداً</span></span>
<span class="line"><span></span></span>
<span class="line"><span>long_mode_start:</span></span>
<span class="line"><span>    ; تصفير جميع المسجلات المقطعية للبيانات</span></span>
<span class="line"><span>    mov ax, 0</span></span>
<span class="line"><span>    mov ss, ax</span></span>
<span class="line"><span>    mov ds, ax</span></span>
<span class="line"><span>    mov es, ax</span></span>
<span class="line"><span>    mov fs, ax</span></span>
<span class="line"><span>    mov gs, ax</span></span>
<span class="line"><span></span></span>
<span class="line"><span>    ; استدعاء قلب نظام التشغيل (Rust)</span></span>
<span class="line"><span>    call kernel_main</span></span>
<span class="line"><span></span></span>
<span class="line"><span>    ; في حال قررت دالة Rust لسبب غريب أن تعود إلى هنا،</span></span>
<span class="line"><span>    ; سندخل في حالة توقف أبدي لتجنب تنفيذ تعليمات عشوائية من الذاكرة.</span></span>
<span class="line"><span>.hang:</span></span>
<span class="line"><span>    cli     ; إيقاف المقاطعات (Interrupts)</span></span>
<span class="line"><span>    hlt     ; إيقاف المعالج لتقليل استهلاك الطاقة</span></span>
<span class="line"><span>    jmp .hang</span></span></code></pre></div><hr><div class="tip custom-block"><p class="custom-block-title">نهاية رحلة الإقلاع</p><p>بمجرد تنفيذ <code>call kernel_main</code>، تنتهي مسؤولية كود الـ Assembly، ونسلم الراية بالكامل للغة <strong>Rust</strong>. الآن يمكنك استكشاف الكود في مجلد <code>kernel/core/lib.rs</code>.</p></div>`,9)])])}const u=a(t,[["render",l]]);export{_ as __pageData,u as default};
