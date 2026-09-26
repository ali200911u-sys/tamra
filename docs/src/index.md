---
layout: home

hero:
  name: "QOS"
  text: "نظام تشغيل QOS الموزع"
  tagline: نظام تشغيل حديث موزع فائق الأمان مبني بلغة Rust لمعمارية المايكروكيرنل الموزعة (QOS Kernel Kernel)
  actions:
    - theme: brand
      text: اقرأ التوثيق ←
      link: /docs/
    - theme: alt
      text: GitHub
      link: https://github.com/qtoom

features:
  - icon: 🛡️
    title: نواة QOS الميكروكيرنل
    details: نواة دقيقة معزولة بالكامل بـ CR3 مستقل لكل عملية، وحماية عتادية W^X و NXE مع نظام منافذ الصلاحيات (Capability Ports).
  - icon: 🧩
    title: معمارية خدمات فضاء المستخدم
    details: كل ميزة في نظام QOS (سائق الشاشة، لوحة المفاتيح، نظام الملفات) عبارة عن خادم مستقل في Ring 3 يتواصل عبر الـ IPC.
  - icon: ⚡
    title: عقد ABI ثابت (qos_api)
    details: فصل تام بين النواة وتطبيقات النظام عبر واجهة استدعاءات ثابتة تضمن عدم انكسار البرامج مستقبلاً عند تحديث النواة.
  - icon: 🦀
    title: 100% Rust & Bare Metal
    details: استغلال سلامة الذاكرة في Rust بدون Garbage Collector وبدون أي Undefined Behavior في الكود الأساسي.
---
