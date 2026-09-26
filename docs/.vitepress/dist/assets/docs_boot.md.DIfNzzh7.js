import{_ as s,o as n,c as e,ag as p}from"./chunks/framework.CrXGS008.js";const g=JSON.parse('{"title":"مرحلة الإقلاع (Boot)","description":"","frontmatter":{},"headers":[],"relativePath":"docs/boot.md","filePath":"docs/boot.md"}'),t={name:"docs/boot.md"};function l(o,a,i,c,r,d){return n(),e("div",null,[...a[0]||(a[0]=[p(`<h1 id="مرحلة-الإقلاع-boot" tabindex="-1">مرحلة الإقلاع (Boot) <a class="header-anchor" href="#مرحلة-الإقلاع-boot" aria-label="Permalink to &quot;مرحلة الإقلاع (Boot)&quot;">​</a></h1><h2 id="المسار-الكامل" tabindex="-1">المسار الكامل <a class="header-anchor" href="#المسار-الكامل" aria-label="Permalink to &quot;المسار الكامل&quot;">​</a></h2><div class="language- vp-adaptive-theme"><button title="Copy Code" class="copy"></button><span class="lang"></span><pre class="shiki shiki-themes github-light github-dark vp-code" tabindex="0"><code><span class="line"><span>BIOS</span></span>
<span class="line"><span> └─▶ GRUB2 (Multiboot2)</span></span>
<span class="line"><span>      └─▶ _start @ start.asm (32-bit Protected Mode)</span></span>
<span class="line"><span>           ├─ فحص CPUID</span></span>
<span class="line"><span>           ├─ فحص Long Mode</span></span>
<span class="line"><span>           ├─ تفعيل SSE</span></span>
<span class="line"><span>           ├─ بناء Page Tables (Identity Map 0–2GB)</span></span>
<span class="line"><span>           ├─ تفعيل PAE + Long Mode EFER + Paging</span></span>
<span class="line"><span>           └─▶ long_mode_start @ long_mode_start.asm (64-bit)</span></span>
<span class="line"><span>                └─▶ kernel_main() @ Rust</span></span></code></pre></div><h2 id="لماذا-لا-يمكن-تجريد-هذه-المرحلة؟" tabindex="-1">لماذا لا يمكن تجريد هذه المرحلة؟ <a class="header-anchor" href="#لماذا-لا-يمكن-تجريد-هذه-المرحلة؟" aria-label="Permalink to &quot;لماذا لا يمكن تجريد هذه المرحلة؟&quot;">​</a></h2><p>الإقلاع يعتمد كلياً على بروتوكول المنصة:</p><ul><li><strong>x86_64</strong>: BIOS ← GRUB ← Multiboot2 ← 32-bit PM ← Long Mode</li><li><strong>ARM64</strong>: UEFI ← Bootloader ← EL1 ← MMU Setup</li></ul><p>لكل معمارية بروتوكول مختلف تماماً، لذلك كود الإقلاع <strong>بالتعريف</strong> غير قابل للتجريد وهو دائماً في <code>boot/x86_64/</code> منفصلاً عن الـ core.</p><h2 id="إعداد-page-tables" tabindex="-1">إعداد Page Tables <a class="header-anchor" href="#إعداد-page-tables" aria-label="Permalink to &quot;إعداد Page Tables&quot;">​</a></h2><p>نستخدم <strong>Huge Pages</strong> بحجم 2MB لتبسيط الإعداد في المرحلة الأولى:</p><div class="language-nasm vp-adaptive-theme"><button title="Copy Code" class="copy"></button><span class="lang">nasm</span><pre class="shiki shiki-themes github-light github-dark vp-code" tabindex="0"><code><span class="line"><span>; ربط p3 بـ p2 (Identity map لأول 1GB)</span></span>
<span class="line"><span>mov eax, p2_table</span></span>
<span class="line"><span>or eax, 0b11          ; Present + Writable</span></span>
<span class="line"><span>mov [p3_table], eax</span></span>
<span class="line"><span></span></span>
<span class="line"><span>; ملء جدول p2: كل مدخل = index * 2MB | HugePage | Present | Writable</span></span>
<span class="line"><span>mov ecx, 0</span></span>
<span class="line"><span>.loop:</span></span>
<span class="line"><span>    mov eax, 0x200000</span></span>
<span class="line"><span>    mul ecx</span></span>
<span class="line"><span>    or eax, 0b10000011   ; Present + Writable + HugePage</span></span>
<span class="line"><span>    mov [p2_table + ecx * 8], eax</span></span>
<span class="line"><span>    inc ecx</span></span>
<span class="line"><span>    cmp ecx, 512</span></span>
<span class="line"><span>    jne .loop</span></span></code></pre></div><h2 id="الانتقال-إلى-64-bit" tabindex="-1">الانتقال إلى 64-bit <a class="header-anchor" href="#الانتقال-إلى-64-bit" aria-label="Permalink to &quot;الانتقال إلى 64-bit&quot;">​</a></h2><div class="language-nasm vp-adaptive-theme"><button title="Copy Code" class="copy"></button><span class="lang">nasm</span><pre class="shiki shiki-themes github-light github-dark vp-code" tabindex="0"><code><span class="line"><span>; تحميل GDT الجديد (64-bit code segment)</span></span>
<span class="line"><span>lgdt [gdt64.pointer]</span></span>
<span class="line"><span>; القفز عبر far jump لتحديث CS</span></span>
<span class="line"><span>jmp gdt64.code:long_mode_start</span></span></code></pre></div><div class="warning custom-block"><p class="custom-block-title">ملاحظة مهمة</p><p>الانتقال من 32-bit إلى 64-bit يتطلب <strong>far jump</strong> لتحميل CS من الـ GDT الجديد. أمر <code>jmp</code> عادي لن يعمل.</p></div>`,13)])])}const h=s(t,[["render",l]]);export{g as __pageData,h as default};
