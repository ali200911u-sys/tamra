# التوثيق النصي للمجلدات

هذا القسم مخصص لشرح هيكلية مجلدات النواة (QOS Kernel) التي تمت مناقشتها بشكل مبسط وواضح.

<div class="module-box">
  <div class="module-title">📁 مجلد النواة الأساسي (core)</div>
  <p><strong>الوظيفة:</strong> نقطة البداية والعقل المدبر للنواة بأكملها، حيث يبدأ النظام عمله الفعلي.</p>
  <strong>محتويات المجلد وتفاصيلها:</strong>
  <ul>
    <li><a href="/docs/qos-kernel/folders_documentation/core/lib.rs"><strong><code>lib.rs</code></strong></a>: الملف الوحيد في هذا المجلد، ولكنه الأهم. يحتوي على الدالة الرئيسية <code>kernel_main</code> التي تعمل فور انتهاء مرحلة الإقلاع (Boot).
      <ul>
        <li><strong>مرحلة التهيئة:</strong> يربط جميع أجزاء النظام ويهيئ الذاكرة، المقاطعات، والمجدول.</li>
        <li><strong>تفعيل الخدمات:</strong> يدمج ويطلق الخدمات الأساسية (مثل <code>init</code> و <code>vfs_server</code>) كعمليات منعزلة.</li>
        <li><strong>الإدارة:</strong> يربط قنوات الاتصال (IPC) ويدير تدفق العمل.</li>
      </ul>
    </li>
  </ul>
</div>

<br>

<div class="module-box">
  <div class="module-title">⚙️ مجلد المعمارية (arch)</div>
  <p><strong>الوظيفة:</strong> المنطقة "المحظورة" والوحيدة التي يُسمح لها بالتحدث لغة العتاد والمعالج مباشرة (يدعم <code>x86_64</code>).</p>
  <strong>محتويات المجلد وتفاصيلها:</strong>
  <div style="margin-top: 10px; border-right: 3px solid var(--vp-c-brand-1); padding-right: 15px; background: rgba(100, 100, 100, 0.05); padding: 15px; border-radius: 8px;">
    <div style="font-size: 1.1em; margin-bottom: 10px;"><strong>📁 <code>x86_64/</code></strong> <span style="font-size: 0.85em; opacity: 0.8;">(معمارية الحواسيب التقليدية PC)</span></div>
    <ul style="margin-top: 0;">
      <li><a href="/docs/qos-kernel/folders_documentation/arch/gdt.rs"><strong><code>gdt.rs</code></strong></a>: حارس الأمن الذي يفصل الذاكرة ويحدد الصلاحيات.</li>
      <li><a href="/docs/qos-kernel/folders_documentation/arch/pic.rs"><strong><code>pic.rs</code></strong></a> / <a href="/docs/qos-kernel/folders_documentation/arch/pit.rs"><strong><code>pit.rs</code></strong></a>: متحكم المقاطعات والمؤقت الزمني (نبض النظام).</li>
      <li><a href="/docs/qos-kernel/folders_documentation/arch/syscall.rs"><strong><code>syscall.rs</code></strong></a>: نداءات النظام، وهو الجسر السريع لبرامج المستخدم.</li>
      <li><a href="/docs/qos-kernel/folders_documentation/arch/percpu.rs"><strong><code>percpu.rs</code></strong></a>: دعم تعدد الأنوية (Multi-core) مستقبلاً.</li>
      <li><a href="/docs/qos-kernel/folders_documentation/arch/vga_output.rs"><strong><code>vga_output.rs</code></strong></a>: التطبيق الفعلي للطباعة على الشاشة (VGA).</li>
    </ul>
  </div>
</div>


<br>

<div class="module-box">
  <div class="module-title">🛡️ مجلد التجريد العتادي (hal)</div>
  <p><strong>الوظيفة:</strong> طبقة التجريد العتادي (Hardware Abstraction Layer). يمنع النواة من الاعتماد على عتاد محدد، مما يسهل نقل النظام لمعماريات أخرى (مثل ARM).</p>
  <strong>محتويات المجلد وتفاصيلها:</strong>
  <ul>
    <li><a href="/docs/qos-kernel/folders_documentation/hal/mod.rs"><strong><code>mod.rs</code></strong></a>: يحتوي على واجهات (Traits) موحدة. بدلاً من أن تطبع النواة مباشرة على الشاشة، تطلب الطباعة من كائن <code>TextOutput</code>، والـ HAL يقرر كيف تُطبع بناءً على المعمارية الحالية.</li>
  </ul>
</div>

<br>

<div class="module-box">
  <div class="module-title">🧠 مجلد إدارة الذاكرة (mm)</div>
  <p><strong>الوظيفة:</strong> المحاسب والحارس الذي يراقب كل بايت في الذاكرة (RAM) ويمنع البرامج من اختراق بعضها.</p>
  <strong>محتويات المجلد وتفاصيلها:</strong>
  <ul>
    <li><a href="/docs/qos-kernel/folders_documentation/mm/mod.rs"><strong><code>mod.rs</code></strong></a>: مدير الذاكرة الفيزيائية (PMM). يستخدم تقنية <code>Bitmap</code> مضغوطة لمعرفة أي الأجزاء من الـ RAM متاحة وأيها محجوز.</li>
    <li><a href="/docs/qos-kernel/folders_documentation/mm/vmm.rs"><strong><code>vmm.rs</code></strong></a>: مدير الذاكرة الافتراضية (VMM). يقوم بعزل البرامج عبر إنشاء مساحة ذاكرة مستقلة (CR3) لكل برنامج.</li>
    <li><a href="/docs/qos-kernel/folders_documentation/mm/heap.rs"><strong><code>heap.rs</code></strong></a>: مدير الحجز الديناميكي الخاص بالنواة (للسماح باستخدام Box و Vec).</li>
  </ul>
</div>

<br>

<div class="module-box">
  <div class="module-title">⏱️ مجلد المجدول (sched)</div>
  <p><strong>الوظيفة:</strong> المدير التنفيذي للنظام. يقرر من يعمل من البرامج ومن ينتظر، وينسق عمليات التبديل (Context Switch) بينها.</p>
  <strong>محتويات المجلد وتفاصيلها:</strong>
  <ul>
    <li><a href="/docs/qos-kernel/folders_documentation/sched/mod.rs"><strong><code>mod.rs</code></strong></a>: المجدول الأساسي. يطبق خوارزمية التبديل (Round-Robin) ويوفر دالة إطلاق البرامج.</li>
    <li><a href="/docs/qos-kernel/folders_documentation/sched/task.rs"><strong><code>task.rs</code></strong></a>: تعريف هيكل العملية <code>Task</code> وحالاتها (جاهز، نائم، نشط)، ويحتوي على سجلات المعالج المحفوظة.</li>
    <li><a href="/docs/qos-kernel/folders_documentation/sched/user_init.rs"><strong><code>user_init.rs</code></strong></a>: ملف تاريخي يوضح كيف كانت تتم أول قفزة إلى فضاء المستخدم (Ring 3) في بدايات المشروع.</li>
  </ul>
</div>

<br>

<div class="module-box">
  <div class="module-title">📬 مجلد التواصل والنداءات (ipc)</div>
  <p><strong>الوظيفة:</strong> مركز البريد الآمن الذي يسمح للبرامج المعزولة بالتحدث مع بعضها البعض أو طلب خدمات من النواة.</p>
  <strong>محتويات المجلد وتفاصيلها:</strong>
  <ul>
    <li><a href="/docs/qos-kernel/folders_documentation/ipc/mod.rs"><strong><code>mod.rs</code></strong></a>: يحتوي على موزع نداءات النظام (Syscall Dispatcher). والأهم، يحتوي على طابور رسائل الـ IPC الذي يعتمد على نظام "المنافذ" الآمن (Ports) لمنع إرسال رسائل عشوائية.</li>
  </ul>
</div>

<br>

<div class="module-box">
  <div class="module-title">📦 مجلد محمل البرامج (elf)</div>
  <p><strong>الوظيفة:</strong> فك تشفير البرامج التنفيذية وتحميلها في الذاكرة لتشغيلها.</p>
  <strong>محتويات المجلد وتفاصيلها:</strong>
  <ul>
    <li><a href="/docs/qos-kernel/folders_documentation/elf/mod.rs"><strong><code>mod.rs</code></strong></a>: يقرأ الملفات بصيغة ELF64، يتأكد من صحتها، ويبحث عن القطع القابلة للتحميل (PT_LOAD) لنقلها إلى الـ RAM أو تصفيرها.</li>
  </ul>
</div>

<br>

<div class="module-box">
  <div class="module-title">⚡ مجلد المقاطعات (interrupts)</div>
  <p><strong>الوظيفة:</strong> شبكة الأمان التي تصطاد أخطاء النظام قبل انهياره، وتستقبل إشارات العتاد.</p>
  <strong>محتويات المجلد وتفاصيلها:</strong>
  <ul>
    <li><a href="/docs/qos-kernel/folders_documentation/interrupts/mod.rs"><strong><code>mod.rs</code></strong></a>: يضبط جدول المقاطعات (IDT)، ويحتوي على دوال معالجة الأخطاء الخطيرة (مثل Page Fault)، ويستقبل نبضات المؤقت الزمني.</li>
  </ul>
</div>

<br>

<div class="module-box">
  <div class="module-title">📺 مجلد التعريفات (drivers)</div>
  <p><strong>الوظيفة:</strong> أرشيف يضم التعريفات البدائية للعتاد في مراحل كتابة النظام الأولى.</p>
  <strong>محتويات المجلد وتفاصيلها:</strong>
  <ul>
    <li><a href="/docs/qos-kernel/folders_documentation/drivers/vga.rs"><strong><code>vga.rs</code></strong></a>: تعريف مبدئي للشاشة كان يُستخدم قبل إنشاء طبقة الـ HAL، كُتب لتسهيل اكتشاف الأخطاء في البدايات.</li>
  </ul>
</div>


<br>

<div class="module-box" style="border-right: 5px solid #3b82f6;">
  <div class="module-title">🔗 مجلد واجهة النظام (qos_api) - العقد المقدس</div>
  <p><strong>الوظيفة:</strong> هذه هي "المكتبة القياسية" (Standard Library) الوحيدة والرسمية لنظام QOS. لا توجد libc هنا! أي برنامج يريد التحدث مع المعالج يجب أن يمر من خلال هذا العقد.</p>
  <strong>محتويات المجلد وتفاصيلها:</strong>
  <ul>
    <li><a href="/docs/qos-kernel/folders_documentation/qos_api"><strong><code>lib.rs</code></strong></a>: يحتوي على أرقام الاستدعاءات (Syscall Numbers) الموحدة، دوال الـ Assembly المباشرة، والدوال عالية المستوى (مثل <code>print</code> و <code>spawn</code>).</li>
  </ul>
</div>

<br>

<div class="module-box" style="border-right: 5px solid #f59e0b;">
  <div class="module-title">👋 مجلد الاختبار الأولي (user/hello)</div>
  <p><strong>الوظيفة:</strong> أول برنامج مسالم يعيش في فضاء المستخدم (Ring 3)، يطبع رسالة ترحيبية وينهي نفسه.</p>
  <strong>محتويات المجلد وتفاصيلها:</strong>
  <ul>
    <li><a href="/docs/qos-kernel/folders_documentation/hello"><strong><code>main.rs</code></strong></a>: يوضح كيف نستخدم مكتبة <code>qos_api</code> في العالم الحقيقي لنطبع نصاً بأمان بدون التسبب بانهيار (Panic) للنواة.</li>
  </ul>
</div>
<style>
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
</style>
