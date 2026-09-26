---
layout: doc
sidebar: false
---
<script setup>
import { data as milestones } from './milestones.data.mjs'
</script>

# 🏆 سجل الإنجازات (Milestones)

في هذه الصفحة نوثق رحلتنا الملحمية في بناء نظام `QOS` و `QOS Kernel Kernel` من الصفر المطلق. كل إنجاز كبير يمثل قفزة تقنية ومعمارية في النظام.

<div class="milestones-container">
  <a v-for="m in milestones" :key="m.url" :href="m.url" class="milestone-card">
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
        <p>انقر لقراءة التفاصيل التقنية والتحديات التي تجاوزناها.</p>
      </div>
    </div>
  </a>
</div>

