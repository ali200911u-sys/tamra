---
sidebar: false
title: خادم الشاشة (display_server)
---
<a href="/docs/services/" class="back-link">← العودة للخدمات</a>

# 🖼️ خادم الشاشة (display_server - PID 3)

**خادم الشاشة (display_server)** هو الرسام والنقاش الوحيد في فضاء المستخدم الذي يمتلك صلاحية التحدث مع واجهة العرض. صُمم هذا الخادم ليحل مشكلة التزامن بين التطبيقات المتعددة التي تحاول الكتابة على الشاشة في نفس الوقت.

## الهيكلية ومسؤوليات الخادم

- **المركزية (Centralization):** لا يوجد أي تطبيق يمتلك صلاحية استخدام `sys::draw` لطباعة نصوص على الشاشة مباشرة. جميع التطبيقات ترسل نصوصها في رسالة `DISP_PRINT` إلى هذا الخادم.
- **إدارة الإحداثيات والألوان:** يستقبل الخادم الإحداثيات المطلوبة (العمود، والصف) والألوان (النص، والخلفية)، ويقوم برسمها بطريقة تمنع التداخل (Race Conditions).
- **العزل وتمرير الشاشة:** يتحمل مسؤولية تنظيف الشاشة `DISP_CLEAR`، ومستقبلاً سيقوم بمعالجة التمرير العمودي (Scrolling) لتسهيل عمل موجه الأوامر (Shell).

## محتويات المجلد المصدري (src)
<div class="file-grid">
  <a href="src/main.rs" class="file-card">
    <div class="file-header">
      <div class="file-icon">📄</div>
      <div class="file-name">main.rs</div>
    </div>
    <div class="file-desc">يستقبل طلبات الطباعة ومسح الشاشة (DISP_PRINT) وينفذها بأمان.</div>
  </a>
  <a href="src/protocol.rs" class="file-card">
    <div class="file-header">
      <div class="file-icon">📄</div>
      <div class="file-name">protocol.rs</div>
    </div>
    <div class="file-desc">يحدد ثوابت الألوان وإحداثيات الشاشة (col, row) وهيكل رسالة الطباعة.</div>
  </a>
  <a href="src/vga.rs" class="file-card">
    <div class="file-header">
      <div class="file-icon">📄</div>
      <div class="file-name">vga.rs</div>
    </div>
    <div class="file-desc">طبقة الاتصال المباشرة لتمرير الأوامر إلى النواة عبر qos_api.</div>
  </a>
</div>
