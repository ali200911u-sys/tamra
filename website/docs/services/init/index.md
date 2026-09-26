---
sidebar: false
title: خادم التهيئة (init)
---
<a href="/docs/services/" class="back-link">← العودة للخدمات</a>

# 👑 خادم التهيئة (init - PID 1)

**خادم التهيئة (init)** هو العملية الأولى التي يتم إطلاقها في فضاء المستخدم (Ring 3). يمثل العمود الفقري لآلية التواصل واكتشاف الخدمات في نظام QOS.

## الهيكلية ومسؤوليات الخادم

- **مسجل الخدمات (Registry):** يدير قاعدة بيانات صغيرة في الذاكرة تربط بين اسم الخدمة (مثل `vfs_server`) والمنفذ الخاص بها (Port).
- **اكتشاف الخدمات (Service Discovery):** عندما تعمل خدمة جديدة، ترسل رسالة (`MSG_REGISTER`) لخادم `init`. وعندما يحتاج تطبيق للوصول لخدمة ما، يرسل (`MSG_LOOKUP`) ليتعرف على المنفذ.
- **التشغيل والمتابعة:** في المراحل القادمة، سيكون مسؤولاً عن تشغيل باقي الخوادم (spawn).

## محتويات المجلد المصدري (src)
<div class="file-grid">
  <a href="src/main.rs" class="file-card">
    <div class="file-header">
      <div class="file-icon">📄</div>
      <div class="file-name">main.rs</div>
    </div>
    <div class="file-desc">المدير الرئيسي للخدمة، يقوم باختبار مبدئي ثم يدخل في حلقة لا نهائية للاستماع وتسجيل الخدمات.</div>
  </a>
  <a href="src/protocol.rs" class="file-card">
    <div class="file-header">
      <div class="file-icon">📄</div>
      <div class="file-name">protocol.rs</div>
    </div>
    <div class="file-desc">يحدد بروتوكول وتصميم الرسائل (MSG_REGISTER, MSG_LOOKUP) وتخطيط الـ 256 بايت.</div>
  </a>
  <a href="src/registry.rs" class="file-card">
    <div class="file-header">
      <div class="file-icon">📄</div>
      <div class="file-name">registry.rs</div>
    </div>
    <div class="file-desc">قاعدة البيانات المصغرة (بدون Heap) لحفظ أسماء الخدمات وأرقام منافذها.</div>
  </a>
</div>
