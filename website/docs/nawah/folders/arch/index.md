---
sidebar: false
title: هندسة المعالج (arch)
---

<a href="/docs/nawah/folders/" class="back-link">← العودة للمجلدات</a>

# 🖥️ هندسة المعالج (arch)

هذا المجلد يحتوي على الملفات التالية. انقر على أي ملف لقراءة الشرح المعماري للأسطر البرمجية:

<div class="file-grid">
  <a href="gdt.rs" class="file-card">
    <div class="file-header">
      <div class="file-icon">📄</div>
      <div class="file-name">gdt.rs</div>
    </div>
    <div class="file-desc">جدول الوصف العالمي وتقسيم الامتيازات (Ring 0 vs Ring 3).</div>
  </a>
  <a href="pic.rs" class="file-card">
    <div class="file-header">
      <div class="file-icon">📄</div>
      <div class="file-name">pic.rs</div>
    </div>
    <div class="file-desc">برمجة شريحة التحكم بالمقاطعات (8259 PIC).</div>
  </a>
  <a href="pit.rs" class="file-card">
    <div class="file-header">
      <div class="file-icon">📄</div>
      <div class="file-name">pit.rs</div>
    </div>
    <div class="file-desc">المؤقت الزمني (Timer) لتنظيم الجدولة.</div>
  </a>
  <a href="percpu.rs" class="file-card">
    <div class="file-header">
      <div class="file-icon">📄</div>
      <div class="file-name">percpu.rs</div>
    </div>
    <div class="file-desc">البيانات الخاصة بكل معالج منفصل (لاستخدامات Multi-core مستقبلاً).</div>
  </a>
  <a href="syscall.rs" class="file-card">
    <div class="file-header">
      <div class="file-icon">📄</div>
      <div class="file-name">syscall.rs</div>
    </div>
    <div class="file-desc">نقطة الدخول السريعة لاستدعاءات النظام.</div>
  </a>
  <a href="vga_output.rs" class="file-card">
    <div class="file-header">
      <div class="file-icon">📄</div>
      <div class="file-name">vga_output.rs</div>
    </div>
    <div class="file-desc">ربط سائق الشاشة بطبقة الـ HAL.</div>
  </a>
</div>
