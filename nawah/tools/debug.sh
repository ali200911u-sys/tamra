#!/bin/bash
set -e

KERNEL_DIR="$(cd "$(dirname "$0")/.." && pwd)"
ELF="$KERNEL_DIR/target/x86_64-nawah/debug/nawah.elf"
ISO="$KERNEL_DIR/target/x86_64-nawah/debug/nawah.iso"

echo "🔍 تشغيل QEMU في وضع التصحيح (port 1234)..."
qemu-system-x86_64 \
    -cdrom "$ISO" \
    -m 256M \
    -no-reboot \
    -no-shutdown \
    -display sdl \
    -s -S &

QEMU_PID=$!
sleep 0.5

gdb "$ELF" \
    -ex "target remote :1234" \
    -ex "break kernel_main" \
    -ex "break _start" \
    -ex "continue"

kill $QEMU_PID 2>/dev/null
