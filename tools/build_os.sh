#!/bin/bash
# ═══════════════════════════════════════════════════════════════════════════
# tools/build_os.sh — بناء نظام تشغيل «تمرة» وحزمه فوق نواة Qet4
# ═══════════════════════════════════════════════════════════════════════════
set -euo pipefail

export PATH="$HOME/.cargo/bin:$PATH"
CARGO="$HOME/.cargo/bin/cargo"

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
TAMRA_DIR="$(cd "$SCRIPT_DIR/.." && pwd)"
QET4_DIR="$(cd "$TAMRA_DIR/../qet4" && pwd)"
BUILD_OUT="$TAMRA_DIR/target/x86_64-qet4-user/release"
INITRD_IMG="$TAMRA_DIR/target/tamra_initramfs.img"

echo "🔨 [Tamra 1/3] بناء حزم وخدمات نظام تمرة (init, dsd, display, input, vfs, sys_probe)..."
cd "$TAMRA_DIR"
RUSTFLAGS="-D warnings -C link-arg=-T../qet4/boot/user.ld" \
    $CARGO build -Z json-target-spec --release --bin init --bin dsd --bin display --bin input --bin vfs --bin sys_probe

echo "📦 [Tamra 2/3] تعبئة Q4RD initramfs.img..."
python3 "$QET4_DIR/tools/pack_initramfs.py" --out "$INITRD_IMG" \
    "init=$BUILD_OUT/init" \
    "dsd=$BUILD_OUT/dsd" \
    "display=$BUILD_OUT/display" \
    "input=$BUILD_OUT/input" \
    "vfs=$BUILD_OUT/vfs" \
    "sys_probe=$BUILD_OUT/sys_probe"

echo "🚀 [Tamra 3/3] بناء نواة Qet4 + البوت لودر + صورة القرص..."
cd "$QET4_DIR"
SKIP_FLAG=""
for arg in "$@"; do
    [ "$arg" = "--skip-verify" ] && SKIP_FLAG="--skip-verify"
done
INITRAMFS_PATH="$INITRD_IMG" "$QET4_DIR/tools/build.sh" $SKIP_FLAG

echo ""
echo "✅ اكتمل بناء نظام تمرة بنجاح!"
echo "   Initramfs: $INITRD_IMG"
echo "   Disk Image: $QET4_DIR/target/x86_64-qet4/debug/disk.img"
