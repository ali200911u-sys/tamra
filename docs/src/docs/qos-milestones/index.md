---
layout: doc
---
<script setup>
import { data as milestones } from './milestones.data.mjs'
</script>

# 🏆 سجل إنجازات نظام QOS (QOS Milestones)

في هذه الصفحة نوثق المراحل والإنجازات التقنية المكتملة في بناء نظام تشغيل QOS، خوادم فضاء المستخدم، والتطبيقات الأساسية.

<div class="milestones-container">
  <div v-if="!milestones || milestones.length === 0" class="empty-milestones-card">
    <div class="empty-icon">🌱</div>
    <h3>لا توجد إنجازات مسجلة حالياً</h3>
    <p>سيتم تدوين مراحل إطلاق خوادم النظام الأساسية (init_server، vfs_server، display_server، وموجه الأوامر shell) هنا فور اكتمالها.</p>
  </div>

  <a v-else v-for="m in milestones" :key="m.url" :href="m.url" class="milestone-card">
    <div class="m-date-bar">
      <span>⏱️ {{ m.time }}</span>
      <span class="m-divider">•</span>
      <span>📅 {{ m.date }}</span>
      <span class="m-tz">{{ m.timezone }}</span>
    </div>
    <div class="m-content">
      <div class="m-icon">🎯</div>
      <div class="m-details">
        <h3>{{ m.title }}</h3>
        <p>انقر لقراءة التفاصيل التقنية والتحديات التي تم تجاوزها.</p>
      </div>
    </div>
  </a>
</div>

<style>
.milestones-container {
  display: flex;
  flex-direction: column;
  gap: 1.5rem;
  margin-top: 2.5rem;
}

.empty-milestones-card {
  background: var(--vp-c-bg-soft);
  border: 1px dashed var(--vp-c-divider);
  border-radius: 14px;
  padding: 3.5rem 2rem;
  text-align: center;
  direction: rtl;
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 0.75rem;
}

.empty-icon {
  font-size: 3rem;
  line-height: 1;
  margin-bottom: 0.5rem;
}

.empty-milestones-card h3 {
  margin: 0 !important;
  font-size: 1.3rem !important;
  font-weight: 700;
  color: var(--vp-c-text-1);
  font-family: 'Cairo', sans-serif;
  border: none !important;
  padding: 0 !important;
}

.empty-milestones-card p {
  margin: 0 !important;
  font-size: 0.98rem;
  color: var(--vp-c-text-2);
  font-family: 'Cairo', sans-serif;
  max-width: 550px;
  line-height: 1.6;
}

.milestone-card {
  display: block;
  background: var(--vp-c-bg-soft);
  border: 1px solid var(--vp-c-divider);
  border-radius: 12px;
  text-decoration: none !important;
  overflow: hidden;
  transition: transform 0.25s ease, box-shadow 0.25s ease, border-color 0.25s ease;
}

.milestone-card:hover {
  transform: translateY(-4px);
  border-color: var(--vp-c-brand-1);
  box-shadow: 0 10px 30px rgba(96, 165, 250, 0.1);
}

.m-date-bar {
  background: var(--vp-c-bg-mute);
  padding: 0.6rem 1.2rem;
  border-bottom: 1px solid var(--vp-c-divider);
  display: flex;
  align-items: center;
  gap: 0.5rem;
  font-family: 'JetBrains Mono', monospace;
  font-size: 0.85rem;
  color: var(--vp-c-text-2);
}

.m-tz {
  margin-right: auto;
  background: var(--vp-c-brand-soft);
  color: var(--vp-c-brand-1);
  padding: 0.1rem 0.6rem;
  border-radius: 99px;
  font-weight: 600;
  font-size: 0.75rem;
}

.m-divider {
  color: var(--vp-c-divider);
}

.m-content {
  padding: 1.5rem;
  display: flex;
  gap: 1rem;
  align-items: center;
}

.m-icon {
  font-size: 2.5rem;
  line-height: 1;
}

.m-details h3 {
  margin: 0 !important;
  font-size: 1.25rem !important;
  font-weight: 700;
  color: var(--vp-c-text-1);
  font-family: 'Cairo', sans-serif;
  border: none !important;
  padding: 0 !important;
}

.m-details p {
  margin: 0.4rem 0 0 !important;
  font-size: 0.95rem;
  color: var(--vp-c-text-2);
  font-family: 'Cairo', sans-serif;
}
</style>
