---
sidebar: false
title: display_server/src/protocol.rs
---
<a href="/docs/services/display_server/" class="back-link">← العودة لمجلد display_server</a>

# 📄 ملف `protocol.rs`
يحتوي على ثوابت الـ 16 لون (VGA Colors) المستخدمة في الرسم، بالإضافة إلى تخطيط رسالة `DisplayMsg` الثابتة الحجم (256 بايت) والتي تخزن الإحداثيات (row, col) والألوان والنص المطلوب طباعته (حتى 131 حرف).
