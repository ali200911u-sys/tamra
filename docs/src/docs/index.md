---
layout: home
---

<div class="guide-hero">
  <h1>📚 توثيق نظام تشغيل QOS (QOS)</h1>
  <p>اختر مكون النظام الذي تريد استكشاف توثيقه ومعماريته</p>
</div>

<div class="guide-grid">

<a class="guide-card main-component" href="/docs/qos-kernel/">
  <div class="guide-card-icon">🛡️</div>
  <div class="guide-card-body">
    <h3>النواة الدقيقة (QOS Kernel Microkernel)</h3>
    <p>التوثيق المعمق للنواة الدقيقة — النظرة العامة، مستكشف الأكواد، وسجل المراحل والإنجازات التقنية.</p>
    <span class="guide-card-tag core-tag">النواة الأساسية</span>
  </div>
</a>

<a class="guide-card" href="/docs/services/">
  <div class="guide-card-icon">⚙️</div>
  <div class="guide-card-body">
    <h3>خوادم النظام (System Services)</h3>
    <p>معمارية خوادم فضاء المستخدم في Ring 3 — خادم الإدخال، خادم الشاشة والرسوميات، خادم VFS، والعملية الأم Init.</p>
    <span class="guide-card-tag">الخدمات</span>
  </div>
</a>

<a class="guide-card" href="/docs/apps/">
  <div class="guide-card-icon">📱</div>
  <div class="guide-card-body">
    <h3>التطبيقات والواجهات (Apps & Shell)</h3>
    <p>توثيق موجه الأوامر التفاعلي QOS Shell، مدير الملفات، ومكونات واجهة المستخدم.</p>
    <span class="guide-card-tag">التطبيقات</span>
  </div>
</a>

<a class="guide-card" href="/docs/structure/">
  <div class="guide-card-icon">📁</div>
  <div class="guide-card-body">
    <h3>هيكل مشروع QOS</h3>
    <p>دليل معمارية مساحة العمل الكاملة بكل مجلد وملف — فصل النواة والخدمات والتطبيقات.</p>
    <span class="guide-card-tag">المشروع</span>
  </div>
</a>

<a class="guide-card highlight-card" href="/docs/qos-milestones/">
  <div class="guide-card-icon">🏆</div>
  <div class="guide-card-body">
    <h3>الإنجازات (Milestones)</h3>
    <p>المسار الزمني للمراحل والمحطات التقنية المكتملة في بناء نظام تشغيل QOS وخوادمه وتطبيقاته.</p>
    <span class="guide-card-tag milestone-tag">المراحل المكتملة</span>
  </div>
</a>

</div>

<style>
.guide-hero {
  text-align: center;
  padding: 3rem 1rem 1.5rem;
  direction: rtl;
}
.guide-hero h1 {
  font-size: 2.2rem;
  font-weight: 700;
  font-family: 'Cairo', sans-serif;
  margin-bottom: 0.5rem;
}
.guide-hero p {
  font-family: 'Cairo', sans-serif;
  font-size: 1.1rem;
  color: var(--vp-c-text-2);
}
.guide-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(280px, 1fr));
  gap: 1.25rem;
  max-width: 1000px;
  margin: 0 auto;
  padding: 1rem 1.5rem 4rem;
  direction: rtl;
}
.guide-card {
  display: flex;
  flex-direction: column;
  border-radius: 14px;
  border: 1px solid var(--vp-c-divider);
  background: var(--vp-c-bg-soft);
  padding: 1.5rem;
  text-decoration: none !important;
  transition: transform 0.2s ease, box-shadow 0.2s ease, border-color 0.2s ease;
  cursor: pointer;
  gap: 0.75rem;
  direction: rtl;
  text-align: right;
}
.guide-card:hover {
  transform: translateY(-5px);
  border-color: var(--vp-c-brand-1);
  box-shadow: 0 8px 32px rgba(96, 165, 250, 0.18);
}
.guide-card.main-component {
  border-color: var(--vp-c-brand-1);
  background: var(--vp-c-bg-mute);
}
.guide-card-icon { font-size: 2.2rem; line-height: 1; }
.guide-card-body {
  display: flex;
  flex-direction: column;
  gap: 0.4rem;
  text-align: right;
  direction: rtl;
}
.guide-card-body h3 {
  font-size: 1.1rem;
  font-weight: 700;
  font-family: 'Cairo', sans-serif;
  color: var(--vp-c-text-1);
  margin: 0;
  border: none !important;
  padding: 0 !important;
}
.guide-card-body p {
  font-size: 0.88rem;
  color: var(--vp-c-text-2);
  font-family: 'Cairo', sans-serif;
  line-height: 1.65;
  margin: 0;
}
.guide-card-tag {
  display: inline-block;
  margin-top: 0.4rem;
  font-size: 0.75rem;
  font-weight: 600;
  padding: 2px 10px;
  border-radius: 99px;
  background: var(--vp-c-brand-soft);
  color: var(--vp-c-brand-1);
  width: fit-content;
  font-family: 'Cairo', sans-serif;
}
.guide-card-tag.core-tag {
  background: rgba(96, 165, 250, 0.2);
  color: var(--vp-c-brand-1);
}
.guide-card.highlight-card {
  border-color: rgba(234, 179, 8, 0.35);
  background: var(--vp-c-bg-mute);
}
.guide-card.highlight-card:hover {
  transform: translateY(-5px);
  border-color: #eab308;
  box-shadow: 0 12px 35px rgba(234, 179, 8, 0.2);
}
.guide-card-tag.milestone-tag {
  background: rgba(234, 179, 8, 0.15);
  color: #ca8a04;
}
</style>
