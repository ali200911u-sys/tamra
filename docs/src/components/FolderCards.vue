<template>
<div class="folder-cards-container">

  <!-- مقدمة توضيحية -->
  <div class="structure-intro">
    <div class="intro-badge">🏛️ معمارية مساحة العمل (Workspace Architecture)</div>
    <p class="intro-desc">
      تم تنظيم مشروع <strong>QOS</strong> وفق معمارية الأنظمة الموزعة المتقدمة، حيث ينقسم النظام إلى <strong>5 طبقات رئيسية مستقلة</strong>. كل بطاقة رئيسية تمثل مجلداً أساسياً، وبداخلها مربعات المجلدات الفرعية ومكوناتها.  
      👉 <strong>يمكنك النقر على عنوان أي بطاقة رئيسية لفتح صفحة التوثيق الشاملة لتلك الطبقة، أو النقر على أي ملف للاطلاع على كوده وشرحه التفصيلي.</strong>
    </p>
  </div>

  <!-- شبكة المجلدات الرئيسية -->
  <div class="cards-grid">

    
    <!-- 0. التوثيق النصي للمجلدات -->
    <div class="main-folder-card" style="border-right: 5px solid #ec4899;">
      <div class="card-header">
        <a href="/docs/folders_documentation" class="folder-header-link" title="افتح التوثيق النصي">
          <span class="folder-emoji">📂</span>
          <div class="folder-titles">
            <h3 class="folder-name">التوثيق النصي الشامل للمشروع <span class="nav-arrow">↗</span></h3>
            <span class="folder-sub">نظرة فنية عميقة داخل الكود</span>
          </div>
        </a>
        <div class="header-actions">
          <span class="layer-tag" style="background: rgba(236, 72, 153, 0.12); color: #ec4899; border: 1px solid rgba(236, 72, 153, 0.3);">Documentation</span>
          <a href="/docs/folders_documentation" class="portal-btn" style="color: #ec4899 !important; border-color: #ec4899;">تصفح التوثيق ←</a>
        </div>
      </div>
      <p class="card-desc">
        توثيق نصي عميق (تفصيخ معماري) لكل مجلدات المشروع (النواة، الخدمات، التطبيقات)، يشرح وظيفة كل ملف سطرًا بسطر.
      </p>
    </div>

    <!-- 1. qos-kernel/ (النواة الدقيقة) -->
    <div class="main-folder-card qos-kernel-theme">
      <div class="card-header">
        <a href="/docs/qos-kernel/" class="folder-header-link" title="افتح توثيق النواة">
          <span class="folder-emoji">🛡️</span>
          <div class="folder-titles">
            <h3 class="folder-name">qos-kernel/ <span class="nav-arrow">↗</span></h3>
            <span class="folder-sub">النواة الدقيقة (Microkernel Layer)</span>
          </div>
        </a>
        <div class="header-actions">
          <span class="layer-tag ring0-tag">Ring 0 • Bare Metal</span>
          <a href="/docs/qos-kernel/" class="portal-btn">فتح توثيق النواة ←</a>
        </div>
      </div>
      <p class="card-desc">
        النواة الصلبة عالية الأمان المسؤولة عن إدارة الذاكرة، والجدولة، والتواصل عبر منافذ IPC، ومحمل ELF64، وحماية العتاد W^X و NXE.
      </p>

      <!-- مربعات المجلدات الفرعية -->
      <div class="subfolders-grid">

        <!-- boot/ -->
        <div class="subfolder-box">
          <div class="subfolder-title">
            <span class="sub-icon">🥾</span>
            <span class="sub-name">boot/</span>
          </div>
          <p class="sub-desc">مرحلة الإقلاع المبكرة والانتقال إلى النمط الطويل 64-bit ونقاط الدخول.</p>
          <div class="files-pills">
            <a href="/docs/structure/boot/linker.ld" class="pill ld">linker.ld</a>
            <a href="/docs/structure/boot/x86_64/multiboot_header.asm" class="pill asm">multiboot_header.asm</a>
            <a href="/docs/structure/boot/x86_64/start.asm" class="pill asm">start.asm</a>
            <a href="/docs/structure/boot/x86_64/long_mode_start.asm" class="pill asm">long_mode_start.asm</a>
            <a href="/docs/structure/boot/x86_64/syscall_entry.asm" class="pill asm">syscall_entry.asm</a>
            <a href="/docs/structure/boot/x86_64/context_switch.asm" class="pill asm">context_switch.asm</a>
          </div>
        </div>

        <!-- kernel/arch/ -->
        <div class="subfolder-box">
          <div class="subfolder-title">
            <span class="sub-icon">⚡</span>
            <span class="sub-name">kernel/arch/</span>
          </div>
          <p class="sub-desc">تجريد عتاد المعالج x86_64، جداول GDT/TSS، ومسجلات MSRs للـ Syscalls.</p>
          <div class="files-pills">
            <a href="/docs/structure/kernel/arch/x86_64/gdt.rs" class="pill rs">gdt.rs (TSS)</a>
            <a href="/docs/structure/kernel/arch/x86_64/syscall.rs" class="pill rs">syscall.rs (MSRs)</a>
            <a href="/docs/structure/kernel/arch/x86_64/vga_output.rs" class="pill rs">vga_output.rs</a>
            <span class="pill rs">pic.rs / pit.rs</span>
            <span class="pill rs">percpu.rs</span>
          </div>
        </div>

        <!-- kernel/mm/ -->
        <div class="subfolder-box">
          <div class="subfolder-title">
            <span class="sub-icon">🧠</span>
            <span class="sub-name">kernel/mm/</span>
          </div>
          <p class="sub-desc">إدارة الذاكرة الفيزيائية PMM والافتراضية VMM بـ CR3 مستقل لكل عملية.</p>
          <div class="files-pills">
            <a href="/docs/structure/kernel/mm/mod.rs" class="pill rs">mod.rs (PMM Bitmap)</a>
            <a href="/docs/structure/kernel/mm/vmm.rs" class="pill rs">vmm.rs (4-Level Paging)</a>
            <span class="pill rs">heap.rs (Heap Allocator)</span>
          </div>
        </div>

        <!-- kernel/sched/ -->
        <div class="subfolder-box">
          <div class="subfolder-title">
            <span class="sub-icon">⏱️</span>
            <span class="sub-name">kernel/sched/</span>
          </div>
          <p class="sub-desc">مجدول المهام الدائري، بنية العمليات Task ومنافذ الصلاحيات الأمنية.</p>
          <div class="files-pills">
            <a href="/docs/structure/kernel/sched/mod.rs" class="pill rs">mod.rs (Round-Robin)</a>
            <a href="/docs/structure/kernel/sched/task.rs" class="pill rs">task.rs (Capability Ports)</a>
            <span class="pill rs">user_init.rs</span>
          </div>
        </div>

        <!-- kernel/ipc/ -->
        <div class="subfolder-box">
          <div class="subfolder-title">
            <span class="sub-icon">📬</span>
            <span class="sub-name">kernel/ipc/</span>
          </div>
          <p class="sub-desc">صندوق بريد الرسائل الدائري Mailbox Queue وموزع نداءات النظام Syscalls.</p>
          <div class="files-pills">
            <a href="/docs/structure/kernel/ipc/mod.rs" class="pill rs">mod.rs (Mailbox & Dispatch)</a>
          </div>
        </div>

        <!-- kernel/elf/ -->
        <div class="subfolder-box">
          <div class="subfolder-title">
            <span class="sub-icon">📦</span>
            <span class="sub-name">kernel/elf/</span>
          </div>
          <p class="sub-desc">محمل ملفات ELF64 واستخراج قطع PT_LOAD وأذونات الذاكرة لتشغيل البرامج.</p>
          <div class="files-pills">
            <a href="/docs/structure/kernel/elf/mod.rs" class="pill rs">mod.rs (ELF64 Loader)</a>
          </div>
        </div>

        <!-- kernel/core/ -->
        <div class="subfolder-box">
          <div class="subfolder-title">
            <span class="sub-icon">🎯</span>
            <span class="sub-name">kernel/core/</span>
          </div>
          <p class="sub-desc">نقطة بداية تشغيل النواة kernel_main وربط جميع الأنظمة الفرعية.</p>
          <div class="files-pills">
            <a href="/docs/structure/kernel/core/lib.rs" class="pill rs">lib.rs (kernel_main)</a>
          </div>
        </div>

        <!-- tools/ -->
        <div class="subfolder-box">
          <div class="subfolder-title">
            <span class="sub-icon">🛠️</span>
            <span class="sub-name">tools/</span>
          </div>
          <p class="sub-desc">سكربتات تجميع النواة وبناء صورة الـ ISO وتشغيل المحاكي QEMU.</p>
          <div class="files-pills">
            <a href="/docs/structure/tools/build.sh" class="pill sh">build.sh</a>
            <a href="/docs/structure/tools/run.sh" class="pill sh">run.sh</a>
            <a href="/docs/structure/tools/debug.sh" class="pill sh">debug.sh</a>
          </div>
        </div>

        <!-- qos_api/ -->
        <div class="subfolder-box">
          <div class="subfolder-title">
            <span class="sub-icon">⚡</span>
            <span class="sub-name">qos_api/</span>
          </div>
          <p class="sub-desc">العقد المقدس لنداءات النظام (Syscall ABI): أرقام الاستدعاءات الثابتة والدوال الآمنة.</p>
          <div class="files-pills">
            <span class="pill rs">src/lib.rs (Syscall API)</span>
          </div>
        </div>

      </div>
    </div>

    <!-- 2. services/ (خوادم النظام) -->
    <div class="main-folder-card services-theme">
      <div class="card-header">
        <a href="/docs/services/" class="folder-header-link" title="افتح توثيق خوادم النظام">
          <span class="folder-emoji">⚙️</span>
          <div class="folder-titles">
            <h3 class="folder-name">services/ <span class="nav-arrow">↗</span></h3>
            <span class="folder-sub">خوادم النظام المعزولة (Isolated System Daemons)</span>
          </div>
        </a>
        <div class="header-actions">
          <span class="layer-tag ring3-tag">Ring 3 • Sandboxed Servers</span>
          <a href="/docs/services/" class="portal-btn">فتح توثيق الخوادم ←</a>
        </div>
      </div>
      <p class="card-desc">
        خوادم النظام التي تعمل كعمليات مستقلة تماماً في فضاء المستخدم، كل منها بـ CR3 ومنافذ صلاحيات محددة.
      </p>

      <div class="subfolders-grid">
        <div class="subfolder-box">
          <div class="subfolder-title">
            <span class="sub-icon">👑</span>
            <span class="sub-name">services/init/</span>
          </div>
          <p class="sub-desc">العملية الأم (PID 1): سجل الخدمات (Service Registry) وبدء تشغيل ومراقبة خوادم النظام.</p>
          <div class="files-pills">
            <a href="/docs/services/init" class="pill rs">init (main.rs & registry)</a>
          </div>
        </div>

        <div class="subfolder-box">
          <div class="subfolder-title">
            <span class="sub-icon">⌨️</span>
            <span class="sub-name">services/input_server/</span>
          </div>
          <p class="sub-desc">خادم الإدخال: استقبال أحداث لوحة المفاتيح والماوس وتحويلها لرسائل عبر IPC.</p>
          <div class="files-pills">
            <a href="/docs/services/input_server" class="pill rs">input_server (keyboard & mouse)</a>
          </div>
        </div>

        <div class="subfolder-box">
          <div class="subfolder-title">
            <span class="sub-icon">🖥️</span>
            <span class="sub-name">services/display_server/</span>
          </div>
          <p class="sub-desc">خادم الرسوميات: إدارة مخزن الإطارات (Framebuffer) والنوافذ والرسم في الذاكرة.</p>
          <div class="files-pills">
            <a href="/docs/services/display_server" class="pill rs">display_server (GUI & Window)</a>
          </div>
        </div>

        <div class="subfolder-box">
          <div class="subfolder-title">
            <span class="sub-icon">📁</span>
            <span class="sub-name">services/vfs_server/</span>
          </div>
          <p class="sub-desc">خادم نظام الملفات الافتراضي (VFS): قراءة وكتابة الملفات والوسائط التخزينية.</p>
          <div class="files-pills">
            <a href="/docs/services/vfs_server" class="pill rs">vfs_server (Files & Ramdisk)</a>
          </div>
        </div>
      </div>
    </div>

    <!-- 4. apps/ (التطبيقات والواجهات) -->
    <div class="main-folder-card apps-theme">
      <div class="card-header">
        <a href="/docs/apps/" class="folder-header-link" title="افتح توثيق التطبيقات">
          <span class="folder-emoji">📱</span>
          <div class="folder-titles">
            <h3 class="folder-name">apps/ <span class="nav-arrow">↗</span></h3>
            <span class="folder-sub">تطبيقات وواجهات المستخدم (User Space Applications)</span>
          </div>
        </a>
        <div class="header-actions">
          <span class="layer-tag apps-tag">Ring 3 • User Apps</span>
          <a href="/docs/apps/" class="portal-btn">فتح توثيق التطبيقات ←</a>
        </div>
      </div>
      <p class="card-desc">
        البرامج التفاعلية التي يتفاعل معها المستخدم مباشرة؛ كل تطبيق يعمل في حاوية عتادية معزولة.
      </p>

      <div class="subfolders-grid">
        <div class="subfolder-box">
          <div class="subfolder-title">
            <span class="sub-icon">💻</span>
            <span class="sub-name">apps/shell/</span>
          </div>
          <p class="sub-desc">موجه أوامر نظام QOS (QOS Shell): واجهة سطر الأوامر التفاعلية لتنفيذ البرامج.</p>
          <div class="files-pills">
            <a href="/docs/apps/shell" class="pill rs">shell (Interactive Terminal)</a>
          </div>
        </div>

        <div class="subfolder-box">
          <div class="subfolder-title">
            <span class="sub-icon">🗂️</span>
            <span class="sub-name">apps/file_manager/</span>
          </div>
          <p class="sub-desc">مدير الملفات: تطبيق تصفح المجلدات وإدارة المستندات والملفات.</p>
          <div class="files-pills">
            <a href="/docs/apps/file_manager" class="pill rs">file_manager (File Browser)</a>
          </div>
        </div>

        <div class="subfolder-box">
          <div class="subfolder-title">
            <span class="sub-icon">📝</span>
            <span class="sub-name">apps/text_editor/</span>
          </div>
          <p class="sub-desc">محرر النصوص البرمجي الخفيف المدمج في النظام لكتابة الأكواد والملفات.</p>
          <div class="files-pills">
            <a href="/docs/apps/text_editor" class="pill rs">text_editor (Gap Buffer)</a>
          </div>
        </div>

        <div class="subfolder-box">
          <div class="subfolder-title">
            <span class="sub-icon">👋</span>
            <span class="sub-name">user/hello/</span>
          </div>
          <p class="sub-desc">أول برنامج تنفيذي حقيقي تم بناؤه بـ Rust وتشغيله بنجاح في Ring 3.</p>
          <div class="files-pills">
            <a href="/docs/structure/user/hello" class="pill rs">hello (main.rs)</a>
          </div>
        </div>
      </div>
    </div>

    <!-- 5. docs/ (التوثيق والموقع) -->
    <div class="main-folder-card docs-theme">
      <div class="card-header">
        <a href="/docs/" class="folder-header-link" title="افتح بوابة التوثيق الرئيسية">
          <span class="folder-emoji">📚</span>
          <div class="folder-titles">
            <h3 class="folder-name">docs/ <span class="nav-arrow">↗</span></h3>
            <span class="folder-sub">منظومة التوثيق التفاعلية (Documentation Portal)</span>
          </div>
        </a>
        <div class="header-actions">
          <span class="layer-tag docs-tag">VitePress • Vue 3</span>
          <a href="/docs/" class="portal-btn">بوابة التوثيق الرئيسية ←</a>
        </div>
      </div>
      <p class="card-desc">
        الموقع التفاعلي للتوثيق الشامل للنظام والنواة، مع دعم كامل للغة العربية والوضع المظلم.
      </p>

      <div class="subfolders-grid">
        <div class="subfolder-box">
          <div class="subfolder-title">
            <span class="sub-icon">🌐</span>
            <span class="sub-name">docs/src/</span>
          </div>
          <p class="sub-desc">ملفات المقالات والتوثيق بصيغة Markdown والمكونات التفاعلية المبنية بـ Vue.</p>
          <div class="files-pills">
            <a href="/docs/" class="pill md">index.md</a>
            <a href="/docs/qos-kernel/" class="pill md">docs/qos-kernel/</a>
            <a href="/docs/structure/" class="pill vue">FolderCards.vue</a>
          </div>
        </div>

        <div class="subfolder-box">
          <div class="subfolder-title">
            <span class="sub-icon">⚙️</span>
            <span class="sub-name">docs/.vitepress/</span>
          </div>
          <p class="sub-desc">إعدادات محرك VitePress والشرائط الجانبية وتنسيقات RTL والتصميم المخصص.</p>
          <div class="files-pills">
            <span class="pill js">config.mjs</span>
          </div>
        </div>
      </div>
    </div>

  </div>

</div>
</template>

<style scoped>
.folder-cards-container {
  margin: 1.5rem 0;
  direction: rtl;
  font-family: 'Cairo', sans-serif;
}

/* مقدمة */
.structure-intro {
  margin-bottom: 2rem;
  background: var(--vp-c-bg-soft);
  border: 1px solid var(--vp-c-divider);
  border-radius: 14px;
  padding: 1.25rem 1.5rem;
}
.intro-badge {
  display: inline-block;
  font-size: 0.82rem;
  font-weight: 700;
  color: var(--vp-c-brand-1);
  background: var(--vp-c-brand-soft);
  padding: 3px 12px;
  border-radius: 99px;
  margin-bottom: 0.5rem;
}
.intro-desc {
  margin: 0;
  line-height: 1.7;
  color: var(--vp-c-text-1);
  font-size: 0.95rem;
}

/* شبكة البطاقات الرئيسية */
.cards-grid {
  display: flex;
  flex-direction: column;
  gap: 2rem;
}

/* البطاقة الرئيسية لكل مجلد كبير */
.main-folder-card {
  background: var(--vp-c-bg-soft);
  border: 1.5px solid var(--vp-c-divider);
  border-radius: 16px;
  padding: 1.5rem;
  transition: all 0.25s ease;
  box-shadow: 0 4px 16px rgba(0, 0, 0, 0.04);
}
.main-folder-card:hover {
  border-color: var(--vp-c-brand-1);
  box-shadow: 0 8px 24px rgba(0, 0, 0, 0.08);
}

/* سمات ألوان البطاقات */
.qos-kernel-theme { border-right: 5px solid #ef4444; }
.sdk-theme   { border-right: 5px solid #3b82f6; }
.services-theme { border-right: 5px solid #10b981; }
.apps-theme  { border-right: 5px solid #f59e0b; }
.docs-theme  { border-right: 5px solid #8b5cf6; }

/* ترويسة البطاقة الرئيسية */
.card-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  margin-bottom: 0.75rem;
  flex-wrap: wrap;
  gap: 0.75rem;
}
.folder-header-link {
  display: flex;
  align-items: center;
  gap: 0.75rem;
  text-decoration: none !important;
  transition: transform 0.15s ease;
}
.folder-header-link:hover {
  transform: translateX(-4px);
  text-decoration: none !important;
}
.folder-emoji {
  font-size: 1.85rem;
}
.folder-titles {
  display: flex;
  flex-direction: column;
}
.folder-name {
  margin: 0;
  font-size: 1.35rem;
  font-weight: 800;
  font-family: 'JetBrains Mono', monospace;
  color: var(--vp-c-text-1);
  direction: ltr;
  text-align: right;
  display: flex;
  align-items: center;
  gap: 4px;
}
.nav-arrow {
  font-size: 0.95rem;
  color: var(--vp-c-brand-1);
  opacity: 0.8;
  transition: transform 0.2s ease;
}
.folder-header-link:hover .nav-arrow {
  transform: translateX(-3px) translateY(-2px);
  opacity: 1;
}
.folder-sub {
  font-size: 0.82rem;
  color: var(--vp-c-text-2);
  font-weight: 600;
}
.card-desc {
  color: var(--vp-c-text-2);
  font-size: 0.92rem;
  line-height: 1.6;
  margin: 0 0 1.25rem 0;
}

/* زر التوجه للتوثيق */
.header-actions {
  display: flex;
  align-items: center;
  gap: 0.6rem;
}
.portal-btn {
  font-size: 0.8rem;
  font-weight: 700;
  padding: 4px 12px;
  border-radius: 8px;
  background: var(--vp-c-brand-soft);
  color: var(--vp-c-brand-1) !important;
  border: 1px solid var(--vp-c-brand-1);
  text-decoration: none !important;
  transition: all 0.2s ease;
}
.portal-btn:hover {
  background: var(--vp-c-brand-1);
  color: #fff !important;
  transform: translateX(-2px);
}

/* شارات الطبقات */
.layer-tag {
  font-size: 0.75rem;
  font-weight: 700;
  padding: 4px 10px;
  border-radius: 99px;
  font-family: 'JetBrains Mono', monospace;
}
.ring0-tag    { background: rgba(239, 68, 68, 0.12); color: #ef4444; border: 1px solid rgba(239, 68, 68, 0.3); }
.sdk-tag      { background: rgba(59, 130, 246, 0.12); color: #3b82f6; border: 1px solid rgba(59, 130, 246, 0.3); }
.ring3-tag    { background: rgba(16, 185, 129, 0.12); color: #10b981; border: 1px solid rgba(16, 185, 129, 0.3); }
.apps-tag     { background: rgba(245, 158, 11, 0.12); color: #f59e0b; border: 1px solid rgba(245, 158, 11, 0.3); }
.docs-tag     { background: rgba(139, 92, 246, 0.12); color: #8b5cf6; border: 1px solid rgba(139, 92, 246, 0.3); }

/* شبكة المجلدات الفرعية (المربعات الداخلية) */
.subfolders-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(280px, 1fr));
  gap: 1rem;
}

/* مربع المجلد الفرعي الواحد */
.subfolder-box {
  background: var(--vp-c-bg);
  border: 1px solid var(--vp-c-divider);
  border-radius: 12px;
  padding: 1rem;
  display: flex;
  flex-direction: column;
  transition: all 0.2s ease;
}
.subfolder-box:hover {
  border-color: var(--vp-c-brand-1);
  transform: translateY(-2px);
  box-shadow: 0 4px 12px rgba(0, 0, 0, 0.05);
}
.subfolder-title {
  display: flex;
  align-items: center;
  gap: 0.4rem;
  margin-bottom: 0.4rem;
}
.sub-icon {
  font-size: 1.1rem;
}
.sub-name {
  font-family: 'JetBrains Mono', monospace;
  font-weight: 700;
  font-size: 0.95rem;
  color: var(--vp-c-text-1);
  direction: ltr;
}
.sub-desc {
  font-size: 0.82rem;
  color: var(--vp-c-text-2);
  line-height: 1.5;
  margin: 0 0 0.75rem 0;
  flex-grow: 1;
}

/* شارات الملفات (Pills) */
.files-pills {
  display: flex;
  flex-wrap: wrap;
  gap: 0.35rem;
  direction: ltr;
}
.pill {
  font-family: 'JetBrains Mono', monospace;
  font-size: 0.7rem;
  font-weight: 600;
  padding: 2px 7px;
  border-radius: 6px;
  text-decoration: none !important;
  transition: all 0.15s ease;
  display: inline-block;
}
.pill:hover {
  transform: scale(1.05);
  text-decoration: none !important;
}

.pill.rs   { background: rgba(244, 104, 0, 0.12); color: #f46800; border: 1px solid rgba(244, 104, 0, 0.25); }
.pill.asm  { background: rgba(167, 139, 250, 0.12); color: #a78bfa; border: 1px solid rgba(167, 139, 250, 0.25); }
.pill.sh   { background: rgba(74, 222, 128, 0.12); color: #4ade80; border: 1px solid rgba(74, 222, 128, 0.25); }
.pill.ld   { background: rgba(148, 163, 184, 0.12); color: #94a3b8; border: 1px solid rgba(148, 163, 184, 0.25); }
.pill.toml { background: rgba(56, 189, 248, 0.12); color: #38bdf8; border: 1px solid rgba(56, 189, 248, 0.25); }
.pill.json { background: rgba(234, 179, 8, 0.12); color: #eab308; border: 1px solid rgba(234, 179, 8, 0.25); }
.pill.md   { background: rgba(236, 72, 153, 0.12); color: #ec4899; border: 1px solid rgba(236, 72, 153, 0.25); }
.pill.vue  { background: rgba(66, 184, 131, 0.12); color: #42b883; border: 1px solid rgba(66, 184, 131, 0.25); }
.pill.js   { background: rgba(234, 179, 8, 0.12); color: #eab308; border: 1px solid rgba(234, 179, 8, 0.25); }

@media (max-width: 640px) {
  .subfolders-grid {
    grid-template-columns: 1fr;
  }
  .card-header {
    flex-direction: column;
    align-items: flex-start;
  }
}
</style>
