---
name: maintain_master_plan
description: Ensures the agent always reads and updates the MASTER_PLAN artifact to maintain long-term memory across sessions.
trigger: always_on
---

# قواعد ذاكرة المشروع (Project Memory)

1. **الاسترجاع (Retrieval):** عند بدء أي جلسة جديدة أو محادثة، أو إذا فقدت سياق المشروع (Context)، يجب عليك فوراً قراءة ملف `MASTER_PLAN_PHASE_0_1.md` (أو أي ملف يحمل اسم `MASTER_PLAN`) الموجود في مجلد الـ Artifacts الخاص بالمحادثة، وذلك لمعرفة أين وصلنا في بناء نظام `Dijlah OS / Nawah Kernel`.
2. **التحديث (Updating):** عندما نقوم بإنجاز خطوة معمارية كبيرة (مثل إكمال توثيق مجلد، أو كتابة ميزة جديدة كـ Paging أو Drivers)، يجب عليك تحديث هذا الملف للحفاظ على المعرفة للمحادثات المستقبلية.
