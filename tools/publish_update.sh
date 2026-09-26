#!/bin/bash
# سكريبت نشر التحديثات لنظام QOS (بدون API - عبر Git مباشرة)
# الاستخدام: ./publish_update.sh v1.0.1 "رسالة التحديث"

VERSION=$1
NOTES=$2

if [ -z "$VERSION" ]; then
    echo "❌ خطأ: يجب تحديد رقم الإصدار. مثال: ./publish_update.sh v1.0.1"
    exit 1
fi

if [ -z "$NOTES" ]; then
    NOTES="تحديث جديد لنظام QOS - $VERSION"
fi

echo "🚀 [1/4] جاري بناء النظام..."
# ./tools/build.sh
mkdir -p releases
# محاكاة لملف النظام
ISO_PATH="releases/qos-latest.iso"
touch "$ISO_PATH" 

echo "📝 [2/4] جاري تحديث ملف معلومات الإصدار (Manifest)..."
# هذا الملف هو ما سيقرأه نظام QOS لمعرفة وجود تحديث
cat << MANIFEST > update_manifest.txt
VERSION=$VERSION
NOTES=$NOTES
DATE=$(date -u +"%Y-%m-%dT%H:%M:%SZ")
MANIFEST

echo "📦 [3/4] جاري تجهيز الملفات لـ Git..."
git add update_manifest.txt releases/qos-latest.iso
# إضافة باقي الملفات إن وجدت
git add . 

echo "🌐 [4/4] جاري الرفع إلى Codeberg..."
git commit -m "🚀 إطلاق إصدار $VERSION: $NOTES"
git tag "$VERSION"
git push origin main
git push origin "$VERSION"

echo "✅ اكتمل النشر بنجاح وبدون أي API!"
echo "يمكن لأجهزة QOS الآن قراءة التحديث من الرابط المباشر للملف."
