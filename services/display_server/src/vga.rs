// ══════════════════════════════════════════════════════════════
// display_server/src/vga.rs
// طبقة رسم على VGA عبر SYS_DRAW (nawah_api::draw)
// ══════════════════════════════════════════════════════════════

use nawah_api as sys;

/// طباعة سلسلة بايتات عند (col, row) بالألوان المحددة
///
/// تتوقف عند عمود 79 — لا تلتف تلقائياً (Phase 5)
pub fn print_at(col: u8, row: u8, text: &[u8], fg: u8, bg: u8) {
    let mut c = col as usize;
    let r     = row as usize;
    for &ch in text {
        if c >= 80 { break; }
        sys::draw(c, r, ch, fg, bg);
        c += 1;
    }
}

/// مسح الشاشة كاملاً بلون خلفية محدد
///
/// يستدعي sys::clear_screen الذي يُرسل 2000 SYS_DRAW
/// TODO Phase 5: تعويض بـ SYS_CLEAR batch syscall
pub fn clear(bg: u8) {
    sys::clear_screen(bg);
}
