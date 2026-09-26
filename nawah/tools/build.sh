#!/bin/bash
set -euo pipefail

# مسارات مطلقة — تعمل من أي مجلد استدعاء
SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
KERNEL_DIR="$(cd "$SCRIPT_DIR/.." && pwd)"
ROOT_DIR="$(cd "$KERNEL_DIR/.." && pwd)"
INIT_DIR="$ROOT_DIR/services/init"
DISP_DIR="$ROOT_DIR/services/display_server"
VFS_DIR="$ROOT_DIR/services/vfs_server"

TARGET="x86_64-nawah"
BUILD_DIR="$KERNEL_DIR/target/$TARGET/debug"

echo "🔨 [1/7] بناء init (PID 1 Service)..."
(cd "$INIT_DIR" && cargo build --release -Z json-target-spec)

echo "🔨 [2/7] بناء display_server (PID 3 Service)..."
(cd "$DISP_DIR" && cargo build --release -Z json-target-spec)

echo "🔨 [3/7] بناء vfs_server (PID 2 Service)..."
(cd "$VFS_DIR" && cargo build --release -Z json-target-spec)

echo "🔨 [4/7] بناء Rust kernel (يضم init.elf + display_server.elf + vfs_server.elf كـ InitRD)..."
cd "$KERNEL_DIR"
cargo build -Z json-target-spec

echo "🔧 [5/7] تجميع Assembly..."
nasm -f elf64 boot/x86_64/multiboot_header.asm -o "$BUILD_DIR/multiboot_header.o"
nasm -f elf64 boot/x86_64/start.asm -o "$BUILD_DIR/start.o"
nasm -f elf64 boot/x86_64/long_mode_start.asm -o "$BUILD_DIR/long_mode_start.o"
nasm -f elf64 boot/x86_64/syscall_entry.asm -o "$BUILD_DIR/syscall_entry.o"
nasm -f elf64 boot/x86_64/context_switch.asm -o "$BUILD_DIR/context_switch.o"

echo "🔗 [6/7] ربط الكود (Linking)..."
ld.lld \
    -T boot/linker.ld \
    "$BUILD_DIR/multiboot_header.o" \
    "$BUILD_DIR/start.o" \
    "$BUILD_DIR/long_mode_start.o" \
    "$BUILD_DIR/syscall_entry.o" \
    "$BUILD_DIR/context_switch.o" \
    "$BUILD_DIR/libnawah.a" \
    -o "$BUILD_DIR/nawah.elf"

echo "💿 [7/7] بناء صورة ISO..."
mkdir -p "$BUILD_DIR/iso/boot/grub"
cp "$BUILD_DIR/nawah.elf" "$BUILD_DIR/iso/boot/"

cat > "$BUILD_DIR/iso/boot/grub/grub.cfg" << 'INNER_EOF'
set timeout=0
set default=0

menuentry "Dijlah OS — Nawah Kernel" {
    multiboot2 /boot/nawah.elf
    boot
}
INNER_EOF

grub-mkrescue -o "$BUILD_DIR/nawah.iso" "$BUILD_DIR/iso"

echo ""
echo "✅ البناء اكتمل!"
echo "   ELF: $BUILD_DIR/nawah.elf"
echo "   ISO: $BUILD_DIR/nawah.iso"
echo ""
echo "   لتشغيل QEMU: ./tools/run.sh"
