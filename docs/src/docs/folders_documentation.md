# 📂 التوثيق النصي للمجلدات (النظام بالكامل)

هذا هو الفهرس الشامل لكل مجلدات ومكونات نظام QOS. من هنا يمكنك استكشاف كل قطعة من الكود وفهم فلسفتها المعمارية.

<br>

<div class="module-box" style="border-right: 5px solid #ef4444;">
  <div class="module-title">🛡️ النواة الدقيقة (qos-kernel)</div>
  <p>هذا المجلد يحتوي على النواة الأساسية، إدارة الذاكرة، المجدول، ومحمل الـ ELF.</p>
  <a href="/docs/qos-kernel/folders_documentation" class="portal-btn" style="width: fit-content;">استكشف التوثيق النصي لمجلدات النواة 👈</a>
</div>

<br>

## ⚙️ خوادم النظام (services)
<div class="module-box" style="border-right: 5px solid #10b981;">
  <div style="font-size: 1.1em; margin-bottom: 10px; color: var(--vp-c-brand-1);"><strong>👑 خادم التهيئة (init - PID 1)</strong></div>
  <p><strong>الوظيفة:</strong> أول من يستيقظ في النظام. هو مدير الموارد، مسجل الخدمات (Registry)، وهو الذي يربط الخوادم ببعضها.</p>
  <ul>
    <li><a href="/docs/services/init"><strong>اكتشف كيف يعمل <code>init</code> من الداخل 👈</strong></a></li>
  </ul>
</div>
<br>
<div class="module-box" style="border-right: 5px solid #10b981;">
  <div style="font-size: 1.1em; margin-bottom: 10px; color: var(--vp-c-brand-1);"><strong>💾 خادم الملفات (vfs_server - PID 2)</strong></div>
  <p><strong>الوظيفة:</strong> مدير التخزين الافتراضي. يعالج مسارات الملفات (مثل <code>/etc/hostname</code>) ويدير المقابض (Handles) للقراءة والكتابة.</p>
  <ul>
    <li><a href="/docs/services/vfs_server"><strong>اكتشف كيف يعمل <code>vfs_server</code> من الداخل 👈</strong></a></li>
  </ul>
</div>
<br>
<div class="module-box" style="border-right: 5px solid #10b981;">
  <div style="font-size: 1.1em; margin-bottom: 10px; color: var(--vp-c-brand-1);"><strong>🖼️ خادم الشاشة (display_server - PID 3)</strong></div>
  <p><strong>الوظيفة:</strong> رسّام النظام. الوحيد الذي يمتلك صلاحية رسم الحروف وتلوينها على الشاشة.</p>
  <ul>
    <li><a href="/docs/services/display_server"><strong>اكتشف كيف يعمل <code>display_server</code> من الداخل 👈</strong></a></li>
  </ul>
</div>
<br>
<div class="module-box" style="border-right: 5px solid #10b981; opacity: 0.7;">
  <div style="font-size: 1.1em; margin-bottom: 10px; color: var(--vp-c-brand-1);"><strong>⌨️ خادم الإدخال (input_server) 🚧</strong></div>
  <p><strong>الوظيفة:</strong> مستقبل ضغطات المفاتيح (قيد التطوير).</p>
</div>

<br>

## 📱 تطبيقات المستخدم والواجهات (apps)

<div class="module-box" style="border-right: 5px solid #f59e0b;">
  <ul><li><a href="/docs/apps/shell"><strong>موجه الأوامر QOS Shell</strong></a></li></ul>
  <p>واجهة التيرمنال التفاعلية المباشرة — استقبال أوامر المستخدم، فحص الذاكرة، تشغيل البرامج، والتحكم بالمهام.</p>
</div>
<br>
<div class="module-box" style="border-right: 5px solid #f59e0b;">
  <ul><li><a href="/docs/apps/file_manager"><strong>مدير الملفات file_manager</strong></a></li></ul>
  <p>تطبيق استعراض وإدارة الملفات والمجلدات في النظام والتعامل مع خادم vfs_server.</p>
</div>
<br>
<div class="module-box" style="border-right: 5px solid #f59e0b;">
  <ul><li><a href="/docs/apps/text_editor"><strong>محرر النصوص text_editor</strong></a></li></ul>
  <p>محرر نصوص خفيف وسريع لكتابة وتعديل الملفات البرمجية والمستندات باستخدام خوارزمية Gap Buffer.</p>
</div>
<br>
<div class="module-box" style="border-right: 5px solid #f59e0b;">
  <ul><li><a href="/docs/structure/user/hello"><strong>أول برنامج حقيقي user/hello</strong></a></li></ul>
  <p>كود وتوثيق أول تطبيق تم بناؤه وتشغيله بنجاح في Ring 3 مع استدعاءات qos_api المباشرة.</p>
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
  margin-bottom: 1.5rem;
}
.module-title {
  font-family: 'Cairo', sans-serif;
  font-weight: 700;
  font-size: 1.05rem;
  color: var(--vp-c-text-1);
  padding-bottom: 0.5rem;
  border-bottom: 1px solid var(--vp-c-divider);
}
.portal-btn {
  font-size: 0.9rem;
  font-weight: 700;
  padding: 6px 16px;
  border-radius: 8px;
  background: var(--vp-c-brand-soft);
  color: var(--vp-c-brand-1) !important;
  border: 1px solid var(--vp-c-brand-1);
  text-decoration: none !important;
  transition: all 0.2s ease;
  display: inline-block;
  margin-top: 10px;
}
.portal-btn:hover {
  background: var(--vp-c-brand-1);
  color: #fff !important;
  transform: translateX(-2px);
}
</style>
