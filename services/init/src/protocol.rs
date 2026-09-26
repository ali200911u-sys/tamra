//! بروتوكول رسائل اكتشاف وتسجيل خدمات نظام دجلة

pub const MSG_REGISTER: u8 = 0x01; // خدمة تسجّل نفسها
pub const MSG_LOOKUP:   u8 = 0x02; // تطبيق يبحث عن خدمة
pub const MSG_SPAWN:    u8 = 0x03; // طلب إطلاق خدمة جديدة
pub const MSG_ACK:      u8 = 0xFF; // نجاح
pub const MSG_NAK:      u8 = 0xFE; // فشل

/// حجم الرسالة الثابت (بايت)
pub const MSG_SIZE: usize = 256;

/// هيكل رسالة خادم init (256 بايت ثابتة)
///
/// تخطيط الذاكرة:
/// [0]:      نوع الرسالة (MSG_*)
/// [1]:      data_len — طول البيانات الفعلي في [18..]
///           ⚠️ محجوز لتحسين مستقبلي (تجنب نسخ 256 بايت لكل رسالة قصيرة)
///           غير مُفعّل حالياً — الكود يعتمد على name_trimmed() بدلاً منه
/// [2..17]:  اسم الخدمة (16 بايت، محشوة بـ \0)
/// [18..25]: بيانات إضافية (pid، port_index)
/// [26..255]: محجوزة
#[derive(Clone, Copy)]
pub struct ServiceMsg {
    pub raw: [u8; MSG_SIZE],
}

impl ServiceMsg {
    pub const fn new() -> Self { Self { raw: [0u8; MSG_SIZE] } }

    pub fn kind(&self)     -> u8    { self.raw[0] }

    /// ⚠️ غير مستخدم حالياً — محجوز لتحسين مستقبلي
    #[allow(dead_code)]
    pub fn data_len(&self) -> u8    { self.raw[1] }

    pub fn name_raw(&self) -> &[u8] { &self.raw[2..18] }

    /// الاسم مقصوصاً عند أول \0 — للطباعة وللمقارنة النظيفة بدون مربعات ■
    pub fn name_trimmed(&self) -> &[u8] {
        let raw = self.name_raw();
        let end = raw.iter().position(|&b| b == 0).unwrap_or(raw.len());
        &raw[..end]
    }

    pub fn extra(&self) -> &[u8] { &self.raw[18..26] }
}
