import os

with open("docs/src/docs/qos-kernel/folders_documentation.md", "r", encoding="utf-8") as f:
    folders_doc = f.read()

# Add qos_api box
qos_api_box = """
<br>

<div class="module-box" style="border-right: 5px solid #3b82f6;">
  <div class="module-title">🔗 مجلد واجهة النظام (qos_api) - العقد المقدس</div>
  <p><strong>الوظيفة:</strong> هذه هي "المكتبة القياسية" (Standard Library) الوحيدة والرسمية لنظام QOS. لا توجد libc هنا! أي برنامج يريد التحدث مع المعالج يجب أن يمر من خلال هذا العقد.</p>
  <strong>محتويات المجلد وتفاصيلها:</strong>
  <ul>
    <li><a href="/docs/qos-kernel/folders_documentation/qos_api"><strong><code>lib.rs</code></strong></a>: يحتوي على أرقام الاستدعاءات (Syscall Numbers) الموحدة، دوال الـ Assembly المباشرة، والدوال عالية المستوى (مثل <code>print</code> و <code>spawn</code>).</li>
  </ul>
</div>

<br>

<div class="module-box" style="border-right: 5px solid #f59e0b;">
  <div class="module-title">👋 مجلد الاختبار الأولي (user/hello)</div>
  <p><strong>الوظيفة:</strong> أول برنامج مسالم يعيش في فضاء المستخدم (Ring 3)، يطبع رسالة ترحيبية وينهي نفسه.</p>
  <strong>محتويات المجلد وتفاصيلها:</strong>
  <ul>
    <li><a href="/docs/qos-kernel/folders_documentation/hello"><strong><code>main.rs</code></strong></a>: يوضح كيف نستخدم مكتبة <code>qos_api</code> في العالم الحقيقي لنطبع نصاً بأمان بدون التسبب بانهيار (Panic) للنواة.</li>
  </ul>
</div>
"""

# Append it at the end, right before the </style> tag if possible.
# Actually, the file has <style> at the bottom.
style_index = folders_doc.rfind("<style>")
new_content = folders_doc[:style_index] + qos_api_box + folders_doc[style_index:]

with open("docs/src/docs/qos-kernel/folders_documentation.md", "w", encoding="utf-8") as f:
    f.write(new_content)

# Now create qos_api deep doc
os.makedirs("docs/src/docs/qos-kernel/folders_documentation", exist_ok=True)
with open("docs/src/docs/qos-kernel/folders_documentation/qos_api.md", "w", encoding="utf-8") as f:
    f.write("""# 🔗 تشريح العقد المقدس: `qos_api/src/lib.rs`

أهلاً بك في المنطقة المحرمة! هذه هي نقطة التماس الوحيدة بين برامج المستخدم العادية (التي تعيش في فضاء المستخدم) وبين النواة الجبارة (التي تسكن في Ring 0).

هنا لا توجد مكتبات `libc` ضخمة ولا استدعاءات معقدة. **هنا العقد المقدس** الذي يتفق عليه الجميع.

## 1. أرقام النداءات الثابتة (Syscall Numbers)
```rust
pub const SYS_EXIT: u64 = 0;
pub const SYS_WRITE: u64 = 1;
pub const SYS_SEND: u64 = 2;
pub const SYS_RECV: u64 = 3;
pub const SYS_SPAWN: u64 = 5;
pub const SYS_GET_SENDER: u64 = 6;
pub const SYS_DRAW: u64 = 7;
pub const SYS_READ_KEY: u64 = 8;
```
هذه الأرقام هي شفرة التخاطب بين البرامج والنواة. لا يمكن تغيير هذه الأرقام أبداً لأنها محفورة في ذاكرة كل برنامج تنفيذي يتم بناؤه لهذا النظام!

## 2. لغة التخاطب الصامتة (اتفاقية الاستدعاء ABI)
النواة والبرامج لا يتحدثون عبر متغيرات عادية، بل عبر "مسجلات" المعالج (Registers) مباشرة:
```rust
#[inline(always)]
pub fn syscall3(num: u64, arg1: u64, arg2: u64, arg3: u64) -> u64 {
    let ret: u64;
    unsafe {
        core::arch::asm!(
            "syscall",
            in("rax") num,
            in("rdi") arg1,
            in("rsi") arg2,
            in("rdx") arg3,
            lateout("rax") ret,
            ...
```
نأخذ المعاملات من المستخدم ونحشرها في `rdi` و `rsi` و `rdx`، بينما نضع رقم النداء (مثلاً `1` للطباعة) في المسجل الملكي `rax`، ثم نُطلق صرخة `syscall`! المعالج هنا سينتزع السيطرة من البرنامج فوراً ويسلمها للنواة.

## 3. الدوال عالية المستوى (السحر اللطيف)
لأن المبرمج العادي لا يحب التعامل مع الـ Assembly، قمنا بتغليف هذه الاستدعاءات القاسية بدوال ناعمة جداً:
```rust
pub fn print(s: &str) -> u64 {
    write(s.as_bytes()) // يحول السلسلة النصية إلى بايتات ويستدعي النواة
}

pub fn spawn(elf_data: &[u8]) -> Result<u64, u64> {
    let ret = syscall2(SYS_SPAWN, elf_data.as_ptr() as u64, elf_data.len() as u64);
    if ret >= u64::MAX - 10 { Err(ret) } else { Ok(ret) }
}
```
عندما يكتب المبرمج `qos_api::print("Hello");`، فإنه فعلياً يعبر من هذا الجسر الآمن مباشرة إلى قلب النظام!
""")

# Now create user/hello deep doc
with open("docs/src/docs/qos-kernel/folders_documentation/hello.md", "w", encoding="utf-8") as f:
    f.write("""# 👋 تشريح أول كائن حي: `user/hello/src/main.rs`

هذا الملف الصغير هو إثبات قاطع على أن معمارية نظامنا العظيم تعمل بشكل مثالي. إنه أول برنامج "غريب" ومستقل يتم تحميله وتشغيله بنجاح داخل النظام.

## 1. التمرد على النظام القياسي
```rust
#![no_std]
#![no_main]

use qos_api;
```
هذا البرنامج يرفض استخدام مكتبة `std` الخاصة بـ Rust أو `libc` الخاصة بـ Linux. إنه يطلب مكتبتنا القياسية الخاصة `qos_api` لكي يتحدث لغة النظام.

## 2. الدخول إلى الحياة
```rust
#[no_mangle]
pub extern "C" fn _start() -> ! {
    qos_api::print("[Hello] First real ELF program on QOS!\\n");
    
    // إنهاء بسلام
    qos_api::exit();
}
```
البرنامج يبدأ من دالة `_start` وليس `main`. 
الخطوة الأولى: يقوم باستدعاء دالة `print` التي بدورها تقوم بتجهيز مسجلات المعالج وضرب جرس الـ `syscall` لتستيقظ النواة وتطبع النص.
الخطوة الثانية والأهم: يستدعي `exit`. ماذا لو لم يستدعِها؟ سيعود البرنامج إلى نقطة الصفر (التي لا تحتوي على شيء) وسينهار المعالج وتغضب النواة وتقتله بخطأ (Page Fault)! 

هكذا بنينا نظاماً صارماً: إما أن تنهي حياتك بسلام عبر `exit()`، أو تقتلك النواة لانتهاكك الحدود!
""")
