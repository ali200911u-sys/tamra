# 📦 محمل البرامج `elf/mod.rs` (ELF64 Loader)

هل تساءلت يوماً كيف يفهم نظام التشغيل الملفات التنفيذية (ملفات الـ `.exe` في Windows، أو ملفات الـ `ELF` في Linux وQOS)؟
هذا الملف هو المسؤول عن فك تشفير هذا الملف المجهول وتحويله إلى برنامج حي يركض في الذاكرة!

## 1. ما هو الـ ELF؟
كل برنامج مجمع (Compiled) بلغة C أو Rust يبدأ بترويسة (Header) تسمى ELF، وفيها "كلمة سر" (Magic Bytes) لتثبت هويتها:
```rust
/// السحر: 0x7F 'E' 'L' 'F'
const ELF_MAGIC: [u8; 4] = [0x7F, b'E', b'L', b'F'];
```

## 2. قراءة الترويسة الرئيسية
تقوم النواة بالتأكد من أن هذا الملف موجه خصيصاً لها (64-bit، x86_64):
```rust
pub fn parse_elf64(data: &[u8]) -> Result<ElfInfo, &'static str> {
    let hdr = unsafe { &*(data.as_ptr() as *const Elf64Header) };

    if hdr.e_machine != 0x3E { return Err("ELF: not x86_64"); } // نرفض برامج الـ ARM مثلاً!
    if data[4] != 2 { return Err("ELF: not 64-bit"); }
```

## 3. العثور على القطع القابلة للتحميل (`PT_LOAD`)
البرنامج ليس كتلة واحدة! هناك جزء للكود (للقراءة فقط والتنفيذ)، وجزء للبيانات المتغيرة (للكتابة)، وجزء للبيانات الفارغة (BSS).
ملف الـ ELF يحتوي على فهارس تخبرنا أين كل قطعة:

```rust
for i in 0..ph_count {
    // ... نقرأ الترويسات الفرعية (Program Headers)
    let phdr = unsafe { &*(data.as_ptr().add(offset) as *const Elf64Phdr) };

    if phdr.p_type != PT_LOAD { continue; } // نتجاهل كل شيء باستثناء ما يجب تحميله

    // نسجل معلومات القطعة: حجمها، موقعها، وهل هي قابلة للكتابة؟
    info.segments[info.segment_count] = LoadSegment {
        vaddr: phdr.p_vaddr,
        file_offset: phdr.p_offset,
        file_size: phdr.p_filesz,
        mem_size: phdr.p_memsz,
        writable: phdr.p_flags & PF_W != 0,
        executable: phdr.p_flags & PF_X != 0,
    };
}
```

> 💡 **معلومة هندسية (The BSS Trick):** تلاحظ أننا حفظنا متغيرين: `file_size` و `mem_size`. لماذا ليسا متطابقين؟
أحياناً، يعرّف المبرمج مصفوفة فارغة ضخمة `[0u8; 1000]`. بدلاً من أن يكون حجم ملف البرنامج كبيراً جداً بسبب أصفار لا فائدة منها، يقول ملف الـ ELF للنواة: "أعطني `1000` بايت في الذاكرة (`mem_size`)، ولكن لا تقرأ لها شيئاً من الملف (`file_size = 0`)، فقط املأها أصفاراً!". هذا ما يعرف بـ (BSS Section).

الآن، النواة أصبحت قادرة على جلب أي ملف ELF، فك شيفرته، وضخه في الـ RAM عبر `sched::spawn_from_elf`!
