#!/bin/bash
set -e

KERNEL_DIR="$(cd "$(dirname "$0")/.." && pwd)"
ISO="$KERNEL_DIR/target/x86_64-nawah/debug/nawah.iso"

if [ ! -f "$ISO" ]; then
    echo "❌ ISO غير موجود — شغّل أولاً: ./tools/build.sh"
    exit 1
fi

echo "🚀 تشغيل Dijlah OS على QEMU..."
echo "   للإيقاف: Ctrl+A ثم X"
echo ""

qemu-system-x86_64 \
    -cdrom "$ISO" \
    -m 256M \
    -no-reboot \
    -no-shutdown \
    -display curses \
    -serial stdio \
    -d cpu_reset
