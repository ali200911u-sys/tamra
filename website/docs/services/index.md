---
sidebar: false
title: خوادم النظام (Services)
---

# ⚙️ خوادم النظام (Services)

هنا تجد تفاصيل كل خادم يعمل في فضاء المستخدم (Ring 3) وكيف يتواصل مع الخوادم الأخرى عبر النواة.

<div class="folder-grid">
  <a href="/docs/services/init" class="folder-card">
    <div class="f-icon">👑</div>
    <div class="f-details">
      <h3>خادم التهيئة (init)</h3>
      <p>العملية الأم (PID 1). مدير الموارد ومسجل الخدمات (Registry).</p>
    </div>
  </a>
  <a href="/docs/services/vfs_server" class="folder-card">
    <div class="f-icon">💾</div>
    <div class="f-details">
      <h3>خادم الملفات (vfs_server)</h3>
      <p>مدير التخزين الافتراضي والمسارات (PID 2).</p>
    </div>
  </a>
  <a href="/docs/services/display_server" class="folder-card">
    <div class="f-icon">🖼️</div>
    <div class="f-details">
      <h3>خادم الشاشة (display_server)</h3>
      <p>رسّام النظام والوحيد الذي يمتلك صلاحية الكتابة على الشاشة (PID 3).</p>
    </div>
  </a>
  <a href="/docs/services/input_server" class="folder-card">
    <div class="f-icon">⌨️</div>
    <div class="f-details">
      <h3>خادم الإدخال (input_server)</h3>
      <p>مستقبل ضغطات المفاتيح وإرسالها للبرامج (قيد التطوير).</p>
    </div>
  </a>
</div>
