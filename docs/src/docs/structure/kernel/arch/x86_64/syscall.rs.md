# 🌉 نداءات النظام `arch/x86_64/syscall.rs`

نداءات النظام (Syscalls) هي الطريقة الوحيدة الآمنة والشرعية لبرنامج المستخدم (Ring 3) أن يطلب خدمة من النواة (Ring 0).

## لماذا لا نستعمل المقاطعات (Int 0x80)؟
قديماً كانت الأنظمة تستخدم الأمر `int 0x80` لطلب النواة. ولكن المعالجات الحديثة (x86_64) وفرت أمرين سريعين جداً `syscall` للذهاب للنواة، و `sysret` للعودة للمستخدم.

## تجهيز المعالج لاستقبال الـ Syscalls
يجب على النواة تعبئة بعض المسجلات العتادية الخاصة (MSRs) لكي يعرف المعالج أين يذهب عندما يضغط المستخدم زر الـ `syscall`:

```rust
pub unsafe fn init() {
    // 1. أين الكود الذي سيعالج النداء؟ (عنوان دالة syscall_entry في الـ Assembly)
    LSTAR::write(VirtAddr::new(syscall_entry as u64));

    // 2. ما هي إعدادات المقاطع (CS/SS) المطلوبة للقفز السريع؟
    STAR::write(
        UserCS::new(0x1B).unwrap(), // User CS
        UserDS::new(0x23).unwrap(), // User DS
        KernelCS::new(0x08).unwrap(), // Kernel CS
        KernelDS::new(0x10).unwrap()  // Kernel DS
    );

    // 3. تفعيل الأوامر العتادية
    EFER::update(|flags| flags.insert(EferFlags::SYSTEM_CALL_EXTENSIONS));
}
```
من خلال هذا الملف، نحن نُسلك جسراً سريعاً جداً يسمح للتطبيقات (مثل `display_server`) بإرسال واستقبال رسائل الـ IPC بأقصى سرعة ممكنة دون المرور عبر بوابات المقاطعات البطيئة!
