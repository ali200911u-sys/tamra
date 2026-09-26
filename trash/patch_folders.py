with open("docs/src/docs/nawah/folders_documentation.md", "r", encoding="utf-8") as f:
    content = f.read()

# We want to insert the new boxes right before the <style> tag.
style_idx = content.find("<style>")

new_boxes = """
<br>

<div class="module-box">
  <div class="module-title">🛡️ مجلد التجريد العتادي (hal)</div>
  <p><strong>الوظيفة:</strong> طبقة التجريد العتادي (Hardware Abstraction Layer). يمنع النواة من الاعتماد على عتاد محدد، مما يسهل نقل النظام لمعماريات أخرى (مثل ARM).</p>
  <strong>محتويات المجلد وتفاصيلها:</strong>
  <ul>
    <li><strong><code>mod.rs</code></strong>: يحتوي على واجهات (Traits) موحدة. بدلاً من أن تطبع النواة مباشرة على الشاشة، تطلب الطباعة من كائن <code>TextOutput</code>، والـ HAL يقرر كيف تُطبع بناءً على المعمارية الحالية.</li>
  </ul>
</div>

<br>

<div class="module-box">
  <div class="module-title">🧠 مجلد إدارة الذاكرة (mm)</div>
  <p><strong>الوظيفة:</strong> المحاسب والحارس الذي يراقب كل بايت في الذاكرة (RAM) ويمنع البرامج من اختراق بعضها.</p>
  <strong>محتويات المجلد وتفاصيلها:</strong>
  <ul>
    <li><strong><code>mod.rs</code></strong>: مدير الذاكرة الفيزيائية (PMM). يستخدم تقنية <code>Bitmap</code> مضغوطة لمعرفة أي الأجزاء من الـ RAM متاحة وأيها محجوز.</li>
    <li><strong><code>vmm.rs</code></strong>: مدير الذاكرة الافتراضية (VMM). يقوم بعزل البرامج عبر إنشاء مساحة ذاكرة مستقلة (CR3) لكل برنامج.</li>
    <li><strong><code>heap.rs</code></strong>: مدير الحجز الديناميكي الخاص بالنواة (للسماح باستخدام Box و Vec).</li>
  </ul>
</div>

<br>

<div class="module-box">
  <div class="module-title">⏱️ مجلد المجدول (sched)</div>
  <p><strong>الوظيفة:</strong> المدير التنفيذي للنظام. يقرر من يعمل من البرامج ومن ينتظر، وينسق عمليات التبديل (Context Switch) بينها.</p>
  <strong>محتويات المجلد وتفاصيلها:</strong>
  <ul>
    <li><strong><code>mod.rs</code></strong>: المجدول الأساسي. يطبق خوارزمية التبديل (Round-Robin) ويوفر دالة إطلاق البرامج.</li>
    <li><strong><code>task.rs</code></strong>: تعريف هيكل العملية <code>Task</code> وحالاتها (جاهز، نائم، نشط)، ويحتوي على سجلات المعالج المحفوظة.</li>
    <li><strong><code>user_init.rs</code></strong>: ملف تاريخي يوضح كيف كانت تتم أول قفزة إلى فضاء المستخدم (Ring 3) في بدايات المشروع.</li>
  </ul>
</div>

<br>

<div class="module-box">
  <div class="module-title">📬 مجلد التواصل والنداءات (ipc)</div>
  <p><strong>الوظيفة:</strong> مركز البريد الآمن الذي يسمح للبرامج المعزولة بالتحدث مع بعضها البعض أو طلب خدمات من النواة.</p>
  <strong>محتويات المجلد وتفاصيلها:</strong>
  <ul>
    <li><strong><code>mod.rs</code></strong>: يحتوي على موزع نداءات النظام (Syscall Dispatcher). والأهم، يحتوي على طابور رسائل الـ IPC الذي يعتمد على نظام "المنافذ" الآمن (Ports) لمنع إرسال رسائل عشوائية.</li>
  </ul>
</div>

<br>

<div class="module-box">
  <div class="module-title">📦 مجلد محمل البرامج (elf)</div>
  <p><strong>الوظيفة:</strong> فك تشفير البرامج التنفيذية وتحميلها في الذاكرة لتشغيلها.</p>
  <strong>محتويات المجلد وتفاصيلها:</strong>
  <ul>
    <li><strong><code>mod.rs</code></strong>: يقرأ الملفات بصيغة ELF64، يتأكد من صحتها، ويبحث عن القطع القابلة للتحميل (PT_LOAD) لنقلها إلى الـ RAM أو تصفيرها.</li>
  </ul>
</div>

<br>

<div class="module-box">
  <div class="module-title">⚡ مجلد المقاطعات (interrupts)</div>
  <p><strong>الوظيفة:</strong> شبكة الأمان التي تصطاد أخطاء النظام قبل انهياره، وتستقبل إشارات العتاد.</p>
  <strong>محتويات المجلد وتفاصيلها:</strong>
  <ul>
    <li><strong><code>mod.rs</code></strong>: يضبط جدول المقاطعات (IDT)، ويحتوي على دوال معالجة الأخطاء الخطيرة (مثل Page Fault)، ويستقبل نبضات المؤقت الزمني.</li>
  </ul>
</div>

<br>

<div class="module-box">
  <div class="module-title">📺 مجلد التعريفات (drivers)</div>
  <p><strong>الوظيفة:</strong> أرشيف يضم التعريفات البدائية للعتاد في مراحل كتابة النظام الأولى.</p>
  <strong>محتويات المجلد وتفاصيلها:</strong>
  <ul>
    <li><strong><code>vga.rs</code></strong>: تعريف مبدئي للشاشة كان يُستخدم قبل إنشاء طبقة الـ HAL، كُتب لتسهيل اكتشاف الأخطاء في البدايات.</li>
  </ul>
</div>

"""

final_content = content[:style_idx] + new_boxes + content[style_idx:]

with open("docs/src/docs/nawah/folders_documentation.md", "w", encoding="utf-8") as f:
    f.write(final_content)
