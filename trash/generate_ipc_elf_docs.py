import os

DOCS_DIR = "docs/src/docs/structure/kernel"

def write_doc(path, content):
    full_path = os.path.join(DOCS_DIR, path)
    os.makedirs(os.path.dirname(full_path), exist_ok=True)
    with open(full_path, "w", encoding="utf-8") as f:
        f.write(content)

# 1. ipc/mod.rs (IPC & Syscalls)
ipc_mod_rs = """# 📬 التواصل بين العمليات (IPC) ونداءات النظام `ipc/mod.rs`

مرحباً بك في مركز البريد الخاص بالنواة الدقيقة! في نظام دجلة (Microkernel)، البرامج معزولة تماماً في غرفها الخاصة (Ring 3). الطريقة الوحيدة لكي يتحدث برنامج مع آخر (أو مع النواة) هي عبر إرسال رسائل أو طلب نداءات نظام (Syscalls).

## 1. موزع النداءات `syscall_dispatch`
عندما يضغط البرنامج على زر `syscall`، ينتقل المعالج إلى النواة وتحديداً إلى هذه الدالة. هنا نقرأ المسجلات لنعرف ماذا يريد البرنامج.

```rust
pub extern "C" fn syscall_dispatch(
    arg1: u64, arg2: u64, arg3: u64, arg4: u64, arg5: u64, syscall_num: u64
) -> u64 {
    match syscall_num {
        SYS_EXIT  => { ... }
        SYS_WRITE => { ... } // الطباعة على الشاشة
        SYS_SEND  => { ... } // إرسال رسالة لبرنامج آخر
        SYS_RECV  => { ... } // قراءة رسالة
        SYS_SPAWN => { ... } // تشغيل برنامج جديد
        _ => u64::MAX,
    }
}
```

## 2. الأمن أولاً (Capability-based IPC)
الميزة الأهم في دجلة (المعروفة داخلياً بـ `CVE-N5`) هي أن البرنامج **لا يرسل رسالة باستخدام رقم الـ PID**.
لو سمحنا بذلك، لقام أي برنامج خبيث بإرسال رسائل عشوائية لـ `PID 1` (مدير النظام) وأغلق النظام!

بدلاً من ذلك، النواة تمنح البرنامج **"منفذاً" (Port)**:
```rust
        SYS_SEND => {
            let port_index = arg1 as usize; // البرنامج يرسل للمنفذ رقم 0، وليس لـ PID 2
            
            // النواة تترجم هذا المنفذ إلى العملية الحقيقية!
            let dest_slot = unsafe { crate::sched::resolve_port(sender_slot, port_index) };
            if dest_slot.is_none() { return u64::MAX - 1; } // لا تملك صلاحية التحدث معه!
            
            // ... (باقي كود الإرسال)
```
هكذا نضمن أن خادم الملفات لا يتلقى رسائل إلا من البرامج التي سمحت لها النواة بذلك!

## 3. طابور الرسائل (Mailbox) والاستيقاظ
ماذا يحدث عندما تقرأ ولم تصلك رسالة بعد `SYS_RECV`؟
```rust
loop {
    let mb = &mut MAILBOXES[my_slot];
    if let Some(msg) = mb.pop() {
        return msg.len as u64; // وجدنا رسالة!
    }
    // لا توجد رسائل؟ نام (Blocked) ولا تستهلك المعالج!
    crate::sched::block_current_task();
    crate::sched::yield_now();
}
```
وعندما يرسل شخص رسالة لك `SYS_SEND`، فإنه ينادي الدالة `wake_task(dest_slot)` لكي توقظك وتكمل عملك!

## 4. حماية الذاكرة العشوائية `validate_user_buffer`
إذا طلب البرنامج من النواة أن تقرأ من المؤشر (Pointer) رقم `0x100`، هل تثق به النواة؟ لا!
دالة `validate_user_buffer` تتأكد أولاً أن هذا المؤشر يقع فعلاً داخل ذاكرة المستخدم، لئلا يخدع البرنامج النواة لتقرأ أو تكتب في مناطق خطيرة (Ring 0)!
"""

# 2. elf/mod.rs (ELF64 Loader)
elf_mod_rs = """# 📦 محمل البرامج `elf/mod.rs` (ELF64 Loader)

هل تساءلت يوماً كيف يفهم نظام التشغيل الملفات التنفيذية (ملفات الـ `.exe` في Windows، أو ملفات الـ `ELF` في Linux ودجلة)؟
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
"""

write_doc("ipc/mod.rs.md", ipc_mod_rs)
write_doc("elf/mod.rs.md", elf_mod_rs)

