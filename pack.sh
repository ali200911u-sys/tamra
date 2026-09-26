#!/bin/bash

# سكريبت لضغط ملفات مشروع QOS
# يقوم بجمع المجلدات الأساسية واستثناء ملفات البناء (target, build, node_modules) والملفات الكبيرة

cd "$(dirname "$0")"

echo "🗑️ جاري حذف النسخة القديمة إذا كانت موجودة..."
rm -f qos.zip

echo "📦 جاري ضغط ملفات المشروع..."

zip -r qos.zip \
    apps/ \
    docs/ \
    nawah/ \
    services/ \
    -x "*/target/*" \
    -x "*/build/*" \
    -x "*/node_modules/*" \
    -x "*/.git/*" \
    -x "*/.agents/*" \
    -x "*/tmp_milestones/*" \
    -x "*/qemu.log" \
    -x "*.iso" \
    -x "*.img" \
    -x "*.bin" \
    -x "*.o" \
    -x "trash/*"

echo "✅ تم الانتهاء بنجاح! تم حفظ الملف باسم qos.zip"
