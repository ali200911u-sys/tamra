---
layout: home
---

<div class="guide-hero">
  <h1>🛡️ توثيق نواة QOS الدقيقة</h1>
  <p>النواة الأساسية عالية الأمان لنظام تشغيل QOS (Microkernel Layer)</p>
</div>

<!-- البوابات الرئيسية الثلاث -->
<div class="guide-grid">

<a class="guide-card" href="/docs/qos-kernel/intro">
  <div class="guide-card-icon">🌊</div>
  <div class="guide-card-body">
    <h3>نظرة عامة على النواة</h3>
    <p>الفلسفة المعمارية لنواة QOS، تجريد العتاد عبر HAL، والتصميم الأمني المعزول.</p>
    <span class="guide-card-tag">المعمارية</span>
  </div>
</a>

<a class="guide-card" href="/docs/qos-kernel/folders_documentation">
  <div class="guide-card-icon">📂</div>
  <div class="guide-card-body">
    <h3>التوثيق النصي للمجلدات</h3>
    <p>شرح تفصيلي ومبسط لهيكلية مجلدات النواة والملفات بداخلها.</p>
    <span class="guide-card-tag">شرح المجلدات</span>
  </div>
</a>

<a class="guide-card highlight-card" href="/docs/qos-kernel/milestones/">
  <div class="guide-card-icon">🏆</div>
  <div class="guide-card-body">
    <h3>سجل الإنجازات (Milestones)</h3>
    <p>المسار الزمني للمراحل المكتملة: من الإقلاع والذاكرة إلى التحصين الأمني ومحمل ELF64.</p>
    <span class="guide-card-tag milestone-tag">المراحل التقنية</span>
  </div>
</a>

</div>

<!-- فهرس ملفات النواة الموثقة تفصيلياً -->
<div class="files-catalog-container">
  <div class="catalog-header">
    <h2>📂 فهرس ملفات كود النواة (File-by-File Documentation)</h2>
    <p>انقر على أي ملف للاطلاع على توثيقه التقني الكامل وشرح أسطر الكود البرمجية بالتفصيل:</p>
  </div>

  <div class="modules-grid">

    <!-- 1. Boot Files -->
    <div class="module-box">
      <div class="module-title">🥾 ملفات الإقلاع (Boot & Low-Level ASM)</div>
      <div class="file-links-list">
        <a href="/docs/structure/boot/linker.ld" class="file-link-item">
          <span class="pill ld">LD</span>
          <span class="file-link-name">linker.ld</span>
          <span class="file-link-desc">خريطة الذاكرة وحدود الأقسام</span>
        </a>
        <a href="/docs/structure/boot/x86_64/multiboot_header.asm" class="file-link-item">
          <span class="pill asm">ASM</span>
          <span class="file-link-name">multiboot_header.asm</span>
          <span class="file-link-desc">ترويسة إقلاع GRUB Multiboot2</span>
        </a>
        <a href="/docs/structure/boot/x86_64/start.asm" class="file-link-item">
          <span class="pill asm">ASM</span>
          <span class="file-link-name">start.asm</span>
          <span class="file-link-desc">نقطة البداية 32-bit وتصفير BSS</span>
        </a>
        <a href="/docs/structure/boot/x86_64/long_mode_start.asm" class="file-link-item">
          <span class="pill asm">ASM</span>
          <span class="file-link-name">long_mode_start.asm</span>
          <span class="file-link-desc">تفعيل وضع 64-bit وتسليم الراية لـ Rust</span>
        </a>
        <a href="/docs/structure/boot/x86_64/syscall_entry.asm" class="file-link-item">
          <span class="pill asm">ASM</span>
          <span class="file-link-name">syscall_entry.asm</span>
          <span class="file-link-desc">بوابة swapgs وتبديل المكدس الآمن</span>
        </a>
        <a href="/docs/structure/boot/x86_64/context_switch.asm" class="file-link-item">
          <span class="pill asm">ASM</span>
          <span class="file-link-name">context_switch.asm</span>
          <span class="file-link-desc">تبديل السياق وترتيب RSP قبل CR3</span>
        </a>
      </div>
    </div>

    <!-- 2. Memory Management -->
    <div class="module-box">
      <div class="module-title">🧠 إدارة الذاكرة (Memory Management)</div>
      <div class="file-links-list">
        <a href="/docs/structure/kernel/mm/mod.rs" class="file-link-item">
          <span class="pill rs">RS</span>
          <span class="file-link-name">mm/mod.rs (PMM)</span>
          <span class="file-link-desc">مدير الذاكرة الفيزيائية و Bitmap Allocator</span>
        </a>
        <a href="/docs/structure/kernel/mm/vmm.rs" class="file-link-item">
          <span class="pill rs">RS</span>
          <span class="file-link-name">mm/vmm.rs (VMM)</span>
          <span class="file-link-desc">الـ 4-Level Paging وفضاء CR3 المستقل وحماية W^X</span>
        </a>
        <a href="/docs/structure/kernel/mm/heap.rs" class="file-link-item">
          <span class="pill rs">RS</span>
          <span class="file-link-name">mm/heap.rs</span>
          <span class="file-link-desc">مدير الحجز الديناميكي و GlobalAlloc لنواة QOS</span>
        </a>
      </div>
    </div>

    <!-- 3. Scheduler & Tasks -->
    <div class="module-box">
      <div class="module-title">⏱️ الجدولة والعمليات (Scheduler & Tasks)</div>
      <div class="file-links-list">
        <a href="/docs/structure/kernel/sched/mod.rs" class="file-link-item">
          <span class="pill rs">RS</span>
          <span class="file-link-name">sched/mod.rs</span>
          <span class="file-link-desc">مجدول Round-Robin ومصفوفة KSTACK_PHYS و spawn_from_elf</span>
        </a>
        <a href="/docs/structure/kernel/sched/task.rs" class="file-link-item">
          <span class="pill rs">RS</span>
          <span class="file-link-name">sched/task.rs</span>
          <span class="file-link-desc">هيكل Task وحالاتها ومنافذ الصلاحيات IpcPort</span>
        </a>
        <a href="/docs/structure/kernel/sched/user_init.rs" class="file-link-item">
          <span class="pill rs">RS</span>
          <span class="file-link-name">sched/user_init.rs</span>
          <span class="file-link-desc">كيف تمت أول قفزة إلى Ring 3 (أثر تاريخي)</span>
        </a>
      </div>
    </div>

    <!-- 4. IPC & Syscalls -->
    <div class="module-box">
      <div class="module-title">📬 التواصل بين العمليات (IPC & Syscalls)</div>
      <div class="file-links-list">
        <a href="/docs/structure/kernel/ipc/mod.rs" class="file-link-item">
          <span class="pill rs">RS</span>
          <span class="file-link-name">ipc/mod.rs</span>
          <span class="file-link-desc">طابور Mailbox الدائري وموزع نداءات النظام Syscalls</span>
        </a>
      </div>
    </div>

    <!-- 5. ELF64 Loader -->
    <div class="module-box">
      <div class="module-title">📦 محمل البرامج (ELF64 Loader)</div>
      <div class="file-links-list">
        <a href="/docs/structure/kernel/elf/mod.rs" class="file-link-item">
          <span class="pill rs">RS</span>
          <span class="file-link-name">elf/mod.rs</span>
          <span class="file-link-desc">تحليل ترويسات PT_LOAD وتهيئة صفحات البرامج في الذاكرة</span>
        </a>
      </div>
    </div>

    <!-- 6. Hardware & CPU -->
    <div class="module-box">
      <div class="module-title">⚡ العتاد والمسجلات (Architecture & Hardware)</div>
      <div class="file-links-list">
        <a href="/docs/structure/kernel/arch/x86_64/gdt.rs" class="file-link-item">
          <span class="pill rs">RS</span>
          <span class="file-link-name">arch/x86_64/gdt.rs</span>
          <span class="file-link-desc">جدول GDT وترتيب مقاطع Ring 3 ومقطع TSS.rsp0</span>
        </a>
        <a href="/docs/structure/kernel/arch/x86_64/syscall.rs" class="file-link-item">
          <span class="pill rs">RS</span>
          <span class="file-link-name">arch/x86_64/syscall.rs</span>
          <span class="file-link-desc">تكوين مسجلات MSRs وتفعيل SCE و NXE عتادياً</span>
        </a>
        <a href="/docs/structure/kernel/arch/x86_64/vga_output.rs" class="file-link-item">
          <span class="pill rs">RS</span>
          <span class="file-link-name">arch/x86_64/vga_output.rs</span>
          <span class="file-link-desc">مشغل الشاشة النصية VGA وطبقة التجريد HAL</span>
        </a>
      </div>
    </div>

    <!-- 7. Core Entry & Tools -->
    <div class="module-box">
      <div class="module-title">🎯 نقطة الدخول وأدوات البناء (Core & Tools)</div>
      <div class="file-links-list">
        <a href="/docs/structure/kernel/core/lib.rs" class="file-link-item">
          <span class="pill rs">RS</span>
          <span class="file-link-name">core/lib.rs</span>
          <span class="file-link-desc">نقطة انطلاق النواة kernel_main وربط الأنظمة</span>
        </a>
        <a href="/docs/structure/tools/build.sh" class="file-link-item">
          <span class="pill sh">SH</span>
          <span class="file-link-name">tools/build.sh</span>
          <span class="file-link-desc">سكربت بناء وتجميع النظام عبر Cargo و NASM</span>
        </a>
        <a href="/docs/structure/tools/run.sh" class="file-link-item">
          <span class="pill sh">SH</span>
          <span class="file-link-name">tools/run.sh</span>
          <span class="file-link-desc">سكربت تشغيل النظام على محاكي QEMU</span>
        </a>
        <a href="/docs/structure/tools/debug.sh" class="file-link-item">
          <span class="pill sh">SH</span>
          <span class="file-link-name">tools/debug.sh</span>
          <span class="file-link-desc">سكربت التنقيح وفحص المسجلات عبر GDB</span>
        </a>
      </div>
    </div>

  </div>
</div>

    <!-- 8. Interrupts & Drivers -->
    <div class="module-box">
      <div class="module-title">⚡ المقاطعات والتعريفات (Interrupts & Drivers)</div>
      <div class="file-links-list">
        <a href="/docs/structure/kernel/interrupts/mod.rs" class="file-link-item">
          <span class="pill rs">RS</span>
          <span class="file-link-name">interrupts/mod.rs</span>
          <span class="file-link-desc">جدول IDT واصطياد أخطاء النظام (Page Faults وغيرها)</span>
        </a>
        <a href="/docs/structure/kernel/drivers/vga.rs" class="file-link-item">
          <span class="pill rs">RS</span>
          <span class="file-link-name">drivers/vga.rs</span>
          <span class="file-link-desc">التعريف القديم للشاشة (أرشيف مرحلة ما قبل الـ HAL)</span>
        </a>
      </div>
    </div>

<style>
.guide-hero {
  text-align: center;
  padding: 3rem 1rem 1.5rem;
  direction: rtl;
}
.guide-hero h1 {
  font-size: 2.3rem;
  font-weight: 700;
  font-family: 'Cairo', sans-serif;
  margin-bottom: 0.5rem;
}
.guide-hero p {
  font-family: 'Cairo', sans-serif;
  font-size: 1.15rem;
  color: var(--vp-c-text-2);
}
.guide-grid {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(280px, 1fr));
  gap: 1.5rem;
  max-width: 1050px;
  margin: 0 auto 3rem;
  padding: 0 1.5rem;
  direction: rtl;
}
.guide-card {
  display: flex;
  flex-direction: column;
  border-radius: 16px;
  border: 1px solid var(--vp-c-divider);
  background: var(--vp-c-bg-soft);
  padding: 1.75rem;
  text-decoration: none !important;
  transition: transform 0.25s ease, box-shadow 0.25s ease, border-color 0.25s ease;
  cursor: pointer;
  gap: 0.75rem;
  direction: rtl;
  text-align: right;
}
.guide-card:hover {
  transform: translateY(-5px);
  border-color: var(--vp-c-brand-1);
  box-shadow: 0 12px 35px rgba(96, 165, 250, 0.18);
}
.guide-card.highlight-card {
  border-color: rgba(234, 179, 8, 0.3);
  background: var(--vp-c-bg-mute);
}
.guide-card-icon { font-size: 2.4rem; line-height: 1; }
.guide-card-body {
  display: flex;
  flex-direction: column;
  gap: 0.4rem;
  text-align: right;
  direction: rtl;
}
.guide-card-body h3 {
  font-size: 1.2rem;
  font-weight: 700;
  font-family: 'Cairo', sans-serif;
  color: var(--vp-c-text-1);
  margin: 0;
  border: none !important;
  padding: 0 !important;
}
.guide-card-body p {
  font-size: 0.92rem;
  color: var(--vp-c-text-2);
  font-family: 'Cairo', sans-serif;
  line-height: 1.65;
  margin: 0;
}
.guide-card-tag {
  display: inline-block;
  margin-top: 0.4rem;
  font-size: 0.78rem;
  font-weight: 600;
  padding: 3px 12px;
  border-radius: 99px;
  background: var(--vp-c-brand-soft);
  color: var(--vp-c-brand-1);
  width: fit-content;
  font-family: 'Cairo', sans-serif;
}
.guide-card-tag.milestone-tag {
  background: rgba(234, 179, 8, 0.15);
  color: #ca8a04;
}

/* فهرس الملفات */
.files-catalog-container {
  max-width: 1050px;
  margin: 0 auto;
  padding: 0 1.5rem 5rem;
  direction: rtl;
}
.catalog-header {
  margin-bottom: 2rem;
  border-bottom: 1px solid var(--vp-c-divider);
  padding-bottom: 1rem;
}
.catalog-header h2 {
  font-family: 'Cairo', sans-serif;
  font-size: 1.6rem;
  font-weight: 700;
  color: var(--vp-c-text-1);
  margin: 0 0 0.5rem 0;
  border: none !important;
}
.catalog-header p {
  color: var(--vp-c-text-2);
  font-size: 0.95rem;
  margin: 0;
}
.modules-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(320px, 1fr));
  gap: 1.5rem;
}
.module-box {
  background: var(--vp-c-bg-soft);
  border: 1px solid var(--vp-c-divider);
  border-radius: 14px;
  padding: 1.25rem;
  display: flex;
  flex-direction: column;
  gap: 0.75rem;
}
.module-title {
  font-family: 'Cairo', sans-serif;
  font-weight: 700;
  font-size: 1.05rem;
  color: var(--vp-c-brand-1);
  padding-bottom: 0.5rem;
  border-bottom: 1px solid var(--vp-c-divider);
}
.file-links-list {
  display: flex;
  flex-direction: column;
  gap: 0.5rem;
}
.file-link-item {
  display: flex;
  align-items: center;
  gap: 0.6rem;
  padding: 0.45rem 0.6rem;
  border-radius: 8px;
  background: var(--vp-c-bg);
  border: 1px solid var(--vp-c-divider);
  text-decoration: none !important;
  transition: all 0.2s ease;
  direction: rtl;
}
.file-link-item:hover {
  border-color: var(--vp-c-brand-1);
  transform: translateX(-3px);
  text-decoration: none !important;
}
.file-link-name {
  font-family: 'JetBrains Mono', monospace;
  font-size: 0.85rem;
  font-weight: 700;
  color: var(--vp-c-text-1);
  direction: ltr;
}
.file-link-desc {
  font-size: 0.75rem;
  color: var(--vp-c-text-2);
  margin-right: auto;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.pill {
  font-family: 'JetBrains Mono', monospace;
  font-size: 0.62rem;
  font-weight: 800;
  padding: 2px 6px;
  border-radius: 4px;
  letter-spacing: 0.02em;
  flex-shrink: 0;
}
.pill.rs   { background: rgba(244, 104, 0, 0.12); color: #f46800; border: 1px solid rgba(244, 104, 0, 0.25); }
.pill.asm  { background: rgba(167, 139, 250, 0.12); color: #a78bfa; border: 1px solid rgba(167, 139, 250, 0.25); }
.pill.sh   { background: rgba(74, 222, 128, 0.12); color: #4ade80; border: 1px solid rgba(74, 222, 128, 0.25); }
.pill.ld   { background: rgba(148, 163, 184, 0.12); color: #94a3b8; border: 1px solid rgba(148, 163, 184, 0.25); }
</style>
