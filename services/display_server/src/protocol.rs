// ══════════════════════════════════════════════════════════════
// display_server/src/protocol.rs
// بروتوكول IPC بين init/clients وdisplay_server
// ══════════════════════════════════════════════════════════════

pub const MSG_SIZE: usize = 256;

// ── ثوابت بروتوكول التسجيل مع init ─────────────────────────
// مكرّرة هنا (نفس نمط vfs_server) — القيم تتطابق مع init/src/protocol.rs
// TODO Phase 5+: نقل لـ `nawah_ipc` crate مشترك يقضي على التكرار كلياً
#[allow(dead_code)] pub const MSG_REGISTER: u8 = 0x01;
#[allow(dead_code)] pub const MSG_ACK:      u8 = 0xFF;
#[allow(dead_code)] pub const MSG_NAK:      u8 = 0xFE;

// ── أوامر display_server ─────────────────────────────────────
/// طباعة نص عند (col, row) بالألوان المحددة
pub const DISP_PRINT:  u8 = 0x01;
/// مسح الشاشة كاملاً بلون خلفية محدد
pub const DISP_CLEAR:  u8 = 0x02;
/// تمرير الشاشة سطراً واحداً للأعلى (Phase 5)
pub const DISP_SCROLL: u8 = 0x03;
/// تأكيد تنفيذ الطلب
pub const DISP_ACK:    u8 = 0xFF;
/// رفض الطلب (حدود خارج النطاق أو opcode مجهول)
pub const DISP_NAK:    u8 = 0xFE;

// ── ألوان VGA (16 لون) ──────────────────────────────────────
pub const COLOR_BLACK:    u8 = 0;
pub const COLOR_BLUE:     u8 = 1;
pub const COLOR_GREEN:    u8 = 2;
pub const COLOR_CYAN:     u8 = 3;
pub const COLOR_RED:      u8 = 4;
pub const COLOR_MAGENTA:  u8 = 5;
pub const COLOR_BROWN:    u8 = 6;
pub const COLOR_LGRAY:    u8 = 7;
pub const COLOR_DGRAY:    u8 = 8;
pub const COLOR_LBLUE:    u8 = 9;
pub const COLOR_LGREEN:   u8 = 10;
pub const COLOR_LCYAN:    u8 = 11;
pub const COLOR_LRED:     u8 = 12;
pub const COLOR_LMAGENTA: u8 = 13;
pub const COLOR_YELLOW:   u8 = 14;
pub const COLOR_WHITE:    u8 = 15;

// ── تخطيط DisplayMsg (256 بايت ثابت) ───────────────────────
// [0]      kind      — نوع الطلب (DISP_*)
// [1]      col       — العمود (0..79)
// [2]      row       — الصف (0..24)
// [3]      fg_color  — لون النص (0..15)
// [4]      bg_color  — لون الخلفية (0..15)
// [5..136] text      — نص ASCII (حتى 131 بايت + null terminator)
// [136..255] reserved
#[repr(C)]
pub struct DisplayMsg {
    pub raw: [u8; MSG_SIZE],
}

impl DisplayMsg {
    pub fn kind(&self)  -> u8  { self.raw[0] }
    pub fn col(&self)   -> u8  { self.raw[1] }
    pub fn row(&self)   -> u8  { self.raw[2] }
    pub fn fg(&self)    -> u8  { self.raw[3] }
    pub fn bg(&self)    -> u8  { self.raw[4] }

    /// يُعيد شريحة النص حتى أول null أو نهاية الحقل (131 بايت)
    pub fn text(&self) -> &[u8] {
        let end = self.raw[5..136]
            .iter()
            .position(|&b| b == 0)
            .unwrap_or(131);
        &self.raw[5..5 + end]
    }

    pub fn reply_ack() -> Self {
        let mut m = [0u8; MSG_SIZE];
        m[0] = DISP_ACK;
        DisplayMsg { raw: m }
    }

    pub fn reply_nak() -> Self {
        let mut m = [0u8; MSG_SIZE];
        m[0] = DISP_NAK;
        DisplayMsg { raw: m }
    }
}
