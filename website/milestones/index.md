---
layout: doc
sidebar: false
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

