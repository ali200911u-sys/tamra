---
sidebar: false
title: خادم الملفات (vfs_server)
---
<a href="/docs/services/" class="back-link">← العودة للخدمات</a>

# 💾 خادم الملفات (vfs_server - PID 2)

**خادم vfs_server** هو مدير نظام الملفات الوهمي (Virtual File System). يقوم بمعالجة مسارات الملفات (مثل `/etc/hostname`) ويدير عمليات الفتح والقراءة وإغلاق الملفات لجميع تطبيقات المستخدم.

## الهيكلية ومسؤوليات الخادم

- **نظام الملفات في الذاكرة (RamFS):** يمتلك نظام ملفات مبدئي مدمج في الذاكرة لتوفير الملفات الأساسية فور الإقلاع.
- **إدارة المقابض (Handles):** يعطي كل تطبيق معرّفاً خاصاً (Handle / FD) للوصول للملف الذي فتحه لمنع تداخل القراءة بين التطبيقات.
- **تفسير المسارات (Path Resolution):** يعالج المسارات المطلقة (Absolute Paths) ويبحث عنها في شجرة المجلدات.

## محتويات المجلد المصدري (src)
<div class="file-grid">
  <a href="src/main.rs" class="file-card">
    <div class="file-header">
      <div class="file-icon">📄</div>
      <div class="file-name">main.rs</div>
    </div>
    <div class="file-desc">يستمع لطلبات البرامج (VFS_OPEN, READ) ويتصل بـ ramfs لجلب البيانات وإرسالها.</div>
  </a>
  <a href="src/protocol.rs" class="file-card">
    <div class="file-header">
      <div class="file-icon">📄</div>
      <div class="file-name">protocol.rs</div>
    </div>
    <div class="file-desc">يحدد رسائل أوامر الملفات وهيكل البيانات المرسلة (VfsMsg).</div>
  </a>
  <a href="src/handles.rs" class="file-card">
    <div class="file-header">
      <div class="file-icon">📄</div>
      <div class="file-name">handles.rs</div>
    </div>
    <div class="file-desc">مدير مقابض الملفات (File Descriptors) لمنع تداخل القراءة بين التطبيقات.</div>
  </a>
  <a href="src/ramfs.rs" class="file-card">
    <div class="file-header">
      <div class="file-icon">📄</div>
      <div class="file-name">ramfs.rs</div>
    </div>
    <div class="file-desc">شجرة نظام الملفات المدمجة في الذاكرة (Read-Only) والمحملة وقت الإقلاع.</div>
  </a>
</div>
