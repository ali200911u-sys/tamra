//! بروتوكول رسائل خادم نظام الملفات الافتراضي (VFS)
//!
//! ## تخطيط الرسالة (256 بايت ثابتة)
//!
//! ```text
//! [0]        kind      — نوع الأمر (VFS_OPEN, VFS_READ, ...)
//! [1]        reply_port — ⚠️ محجوز/غير مُفعّل حالياً
//!                         vfs_server يرد دائماً عبر send(0, ..)
//!                         (ports[0] → init مضمون بـ kernel_grant_port_pair)
//!                         سيُفعَّل مع حل sender_pid الحقيقي في Phase 3.
//! [2]        handle    — مقبض الملف (لـ READ / STAT / CLOSE)
//! [3]        محجوز
//! [4..7]     offset    — إزاحة القراءة (u32 little-endian)
//! [8..11]    len       — عدد البايتات المطلوبة (u32 little-endian)
//! [12..139]  path      — المسار مثل /etc/hostname (128 بايت، null-terminated)
//! [140..255] payload   — بيانات الردّ أو محجوزة (116 بايت)
//! ```

/// حجم الرسالة الثابت — يجب أن يتطابق مع MAX_MSG_LEN في kernel/ipc/mod.rs
pub const MSG_SIZE: usize = 256;

// ══════════════════════════════════════════════════════════════
//  أوامر VFS — طلبات
// ══════════════════════════════════════════════════════════════

pub const VFS_OPEN:  u8 = 0x10; // فتح ملف — path في [12..139]
pub const VFS_READ:  u8 = 0x11; // قراءة — handle + offset + len
pub const VFS_STAT:  u8 = 0x12; // حجم ونوع (ملف/مجلد)
pub const VFS_LIST:  u8 = 0x13; // قائمة محتويات مجلد
pub const VFS_CLOSE: u8 = 0x14; // إغلاق مقبض

// ══════════════════════════════════════════════════════════════
//  ردود VFS
// ══════════════════════════════════════════════════════════════

pub const VFS_ACK:          u8 = 0xF0; // نجاح
pub const VFS_ERR_NOTFOUND: u8 = 0xE1; // الملف غير موجود
pub const VFS_ERR_PERM:     u8 = 0xE2; // أمر غير معروف
pub const VFS_ERR_FULL:     u8 = 0xE3; // جدول المقابض ممتلئ

// ══════════════════════════════════════════════════════════════
//  ثوابت بروتوكول التسجيل مع init
//
//  مكرّرة هنا لأن services/init/ كريت منفصل لا يمكن استيراده.
//  القيم يجب أن تبقى متطابقة مع init/src/protocol.rs.
//  حل دائم: استخراج هذه الثوابت إلى nawah_api أو مكتبة مشتركة (Phase 3+).
// ══════════════════════════════════════════════════════════════

pub const MSG_REGISTER: u8 = 0x01;
#[allow(dead_code)]
pub const MSG_ACK:      u8 = 0xFF;
#[allow(dead_code)]
pub const MSG_NAK:      u8 = 0xFE;

// ══════════════════════════════════════════════════════════════
//  هيكل الرسالة
// ══════════════════════════════════════════════════════════════

/// رسالة VFS موحّدة (256 بايت ثابتة — طلب وردّ بنفس الهيكل)
#[derive(Clone, Copy)]
pub struct VfsMsg {
    pub raw: [u8; MSG_SIZE],
}

impl VfsMsg {
    pub const fn new() -> Self {
        Self { raw: [0u8; MSG_SIZE] }
    }

    // ── قراءة حقول الطلب ──────────────────────────────────────

    pub fn kind(&self)       -> u8    { self.raw[0] }
    pub fn handle(&self)     -> u8    { self.raw[2] }

    pub fn offset(&self) -> u32 {
        u32::from_le_bytes([self.raw[4], self.raw[5], self.raw[6], self.raw[7]])
    }

    pub fn read_len(&self) -> u32 {
        u32::from_le_bytes([self.raw[8], self.raw[9], self.raw[10], self.raw[11]])
    }

    /// المسار مقصوصاً عند أول \0 — بدون مسافات أو مربعات
    pub fn path(&self) -> &[u8] {
        let raw = &self.raw[12..140];
        let end = raw.iter().position(|&b| b == 0).unwrap_or(raw.len());
        &raw[..end]
    }

    /// منطقة payload (140..255) — للردود
    #[allow(dead_code)]
    pub fn payload(&self) -> &[u8] {
        &self.raw[140..256]
    }

    // ── بناء الردود ───────────────────────────────────────────

    /// بناء ردّ نجاح مع handle
    pub fn reply_open(handle: u8) -> Self {
        let mut msg = Self::new();
        msg.raw[0] = VFS_ACK;
        msg.raw[2] = handle;
        msg
    }

    /// بناء ردّ قراءة ناجح مع البيانات في payload
    pub fn reply_read(data: &[u8]) -> Self {
        let mut msg = Self::new();
        msg.raw[0] = VFS_ACK;
        let copy_len = data.len().min(116);
        // طول البيانات الفعلي في [8..11]
        let len_bytes = (copy_len as u32).to_le_bytes();
        msg.raw[8..12].copy_from_slice(&len_bytes);
        msg.raw[140..140 + copy_len].copy_from_slice(&data[..copy_len]);
        msg
    }

    /// بناء ردّ stat (size في [4..7]، is_dir في [2])
    pub fn reply_stat(size: u32, is_dir: bool) -> Self {
        let mut msg = Self::new();
        msg.raw[0] = VFS_ACK;
        msg.raw[2] = if is_dir { 1 } else { 0 };
        msg.raw[4..8].copy_from_slice(&size.to_le_bytes());
        msg
    }

    /// بناء ردّ list — أسماء الملفات مفصولة بـ \n في payload
    pub fn reply_list(data: &[u8]) -> Self {
        Self::reply_read(data) // نفس التخطيط
    }

    /// بناء ردّ خطأ
    pub fn reply_err(code: u8) -> Self {
        let mut msg = Self::new();
        msg.raw[0] = code;
        msg
    }
}
