---
sidebar: false
title: display_server/src/vga.rs
---
<a href="/docs/services/display_server/" class="back-link">← العودة لمجلد display_server</a>

# 📄 ملف `vga.rs`
طبقة مبسطة تغلف استدعاءات النظام (`sys::draw` و `sys::clear_screen`) من مكتبة `qos_api`. تقوم هذه الدوال برسم الحروف فعلياً وتتحقق من عدم تجاوز حدود الشاشة العرضية (80 عمود).
