---
sidebar: false
title: display_server/src/main.rs
---
<a href="/docs/services/display_server/" class="back-link">← العودة لمجلد display_server</a>

# 📄 ملف `main.rs` (المدير الرئيسي)
يقوم الخادم بتهيئة الشاشة، وطباعة رسالة الإقلاع، ثم الدخول في حلقة الاستماع (Event Loop). يعالج أوامر `DISP_PRINT` للطباعة في إحداثيات محددة، و `DISP_CLEAR` لمسح الشاشة.
