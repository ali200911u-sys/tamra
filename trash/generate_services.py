import os

def write_doc(path, content):
    full_path = os.path.join("docs/src/docs/services", path)
    os.makedirs(os.path.dirname(full_path), exist_ok=True)
    with open(full_path, "w", encoding="utf-8") as f:
        f.write(content)

# 1. index.md
index_md = """# ⚙️ خوادم النظام (System Services)

أهلاً بك في فضاء المستخدم (Ring 3)! هنا تبدأ الحياة الحقيقية لنظام **QOS**.
بما أن نواتنا دقيقة (Microkernel)، فهي لا تهتم بالشاشة ولا بالملفات ولا بالكيبورد. كل هذه المهام تم طردها من النواة وتفويضها لبرامج عادية تسمى **الخوادم (Services)**.

هذه الخوادم تتحدث مع بعضها البعض ومع التطبيقات عبر نظام الـ IPC السريع الذي صممناه في النواة. 

<div class="module-box" style="margin-top: 1.5rem;">
  <div style="font-size: 1.1em; margin-bottom: 10px; color: var(--vp-c-brand-1);"><strong>👑 خادم التهيئة (init - PID 1)</strong></div>
  <p><strong>الوظيفة:</strong> أول من يستيقظ في النظام. هو مدير الموارد، مسجل الخدمات (Registry)، وهو الذي يربط الخوادم ببعضها.</p>
  <ul>
    <li><a href="/docs/services/init"><strong>اكتشف كيف يعمل <code>init</code> من الداخل 👈</strong></a></li>
  </ul>
</div>

<div class="module-box" style="margin-top: 1.5rem;">
  <div style="font-size: 1.1em; margin-bottom: 10px; color: var(--vp-c-brand-1);"><strong>💾 خادم الملفات (vfs_server - PID 2)</strong></div>
  <p><strong>الوظيفة:</strong> مدير التخزين الافتراضي. يعالج مسارات الملفات (مثل <code>/etc/hostname</code>) ويدير المقابض (Handles) للقراءة والكتابة.</p>
  <ul>
    <li><a href="/docs/services/vfs_server"><strong>اكتشف كيف يعمل <code>vfs_server</code> من الداخل 👈</strong></a></li>
  </ul>
</div>

<div class="module-box" style="margin-top: 1.5rem;">
  <div style="font-size: 1.1em; margin-bottom: 10px; color: var(--vp-c-brand-1);"><strong>🖼️ خادم الشاشة (display_server - PID 3)</strong></div>
  <p><strong>الوظيفة:</strong> رسّام النظام. الوحيد الذي يمتلك صلاحية رسم الحروف وتلوينها على الشاشة.</p>
  <ul>
    <li><a href="/docs/services/display_server"><strong>اكتشف كيف يعمل <code>display_server</code> من الداخل 👈</strong></a></li>
  </ul>
</div>

<div class="module-box" style="margin-top: 1.5rem; opacity: 0.7;">
  <div style="font-size: 1.1em; margin-bottom: 10px; color: var(--vp-c-brand-1);"><strong>⌨️ خادم الإدخال (input_server) 🚧</strong></div>
  <p><strong>الوظيفة:</strong> مستقبل ضغطات المفاتيح (قيد التطوير).</p>
</div>

<style>
.module-box {
  background: var(--vp-c-bg-soft);
  border: 1px solid var(--vp-c-divider);
  border-radius: 14px;
  padding: 1.25rem;
  display: flex;
  flex-direction: column;
  gap: 0.75rem;
}
</style>
"""

# 2. init.md
init_md = """# 👑 الملك المتوج: تشريح `services/init` (PID 1)

مرحباً بك في غرفة القيادة لـ Ring 3. خادم `init` هو أول برنامج يرى النور في نظام QOS بعد أن تنتهي النواة من تجهيز الذاكرة. بدون هذا الخادم، النظام سيكون عبارة عن أرض قاحلة صامتة.

## 1. الدفتر الذهبي (Service Registry)
كيف يمكن لبرنامج موجه الأوامر (Shell) أن يعرف عنوان خادم الشاشة لكي يطبع النص؟ النواة لا تمتلك دليلاً للهواتف. لذلك، `init` يمتلك دفتراً خاصاً:

```rust
let mut registry = ServiceRegistry::new();
```
بمجرد أن يبدأ أي خادم جديد بالعمل، يرسل رسالة "تسجيل" `MSG_REGISTER` إلى `init`.
يقوم `init` بكتابة اسم الخادم في هذا الدفتر السري. لاحقاً، يمكن لأي برنامج إرسال طلب `MSG_LOOKUP` لسؤال `init` عن مكان أي خدمة!

## 2. خدعة اختبار الدخان (Smoke Test)
في البدايات، وقبل اكتمال الخوادم الأخرى، تركنا خدعة عبقرية داخل `init` لاختبار نفسه:

```rust
let test_name = b"test_svc\\0\\0\\0\\0\\0\\0\\0\\0"; // اسم مستعار
if registry.register(test_name, 1) {
    sys::print("[init] self-test OK: registered test_svc\\n");
}
```
يقوم `init` بتسجيل خدمة وهمية داخل الدفتر، ثم يبحث عنها بـ `lookup`. إذا وجدها، يثبت لنا أن محرك الدفتر الداخلي يعمل بشكل سليم تماماً قبل البدء بمسؤولياته الكبرى!

## 3. حلقة الاستماع الأبدية
عمل `init` لا يتوقف. هو يدخل في حلقة لا نهائية ينتظر فيها وصول الرسائل (IPC):
```rust
loop {
    let received = sys::recv(&mut buf);
    if received == 0 || received == u64::MAX {
        sys::yield_now(); // لا يوجد شيء؟ تنازل عن المعالج فوراً!
        continue;
    }
    
    let msg = ServiceMsg { raw: buf };
    match msg.kind() {
        MSG_REGISTER => { /* تسجيل خادم جديد */ }
        MSG_LOOKUP => { /* البحث عن خادم لتطبيق آخر */ }
        _ => {} 
    }
}
```
هذا هو تجسيد لنمط الحدث (Event-Driven). الخادم ينام، وعندما تصله رسالة يستيقظ، يعالجها، ثم يعود للنوم لتوفير طاقة المعالج!
"""

# 3. vfs_server.md
vfs_md = """# 💾 أمين المكتبة: تشريح `services/vfs_server` (PID 2)

تخيل لو كان بإمكان كل برنامج الكتابة مباشرة على القرص الصلب أو الذاكرة. ستعم الفوضى!
لذلك صممنا خادم الملفات الافتراضي (VFS)، وهو الحارس وأمين المكتبة الوحيد في نظام QOS.

## 1. إعلان الوجود (التسجيل)
أول شيء يفعله أمين المكتبة عند استيقاظه هو إرسال إثبات وجود للملك (`init`):
```rust
let mut reg_msg = [0u8; MSG_SIZE];
reg_msg[0] = MSG_REGISTER;
let name = b"vfs_server\\0\\0\\0\\0\\0\\0";
reg_msg[2..18].copy_from_slice(name);

sys::send(0, &reg_msg); // إرسال الرسالة عبر المنفذ 0 (الذي يربطه النواة بـ init)
```

## 2. الاختبار الذاتي السري
يختبر الـ VFS قدراته داخلياً دون تدخل أحد عبر محاولة قراءة ملف وهمي مبرمج مسبقاً (RamFS):
```rust
let hostname_file = ramfs::lookup_file(b"/etc/hostname");
if let Some(file) = hostname_file {
    let handle_id = handles::open(file);
    // ... قراءة الملف ...
    if &buf[..n] == b"dijlah\\n" { // ⚠️ هذا الدليل سيتم تغييره لاحقاً لـ qos
        sys::print("[vfs] self-test OK: /etc/hostname -> dijlah\\n");
    }
}
```
هذا الكود يؤكد أن طبقة الـ `handles` (مقابض الملفات) تعمل بنجاح دون الحاجة لإرسال رسائل شبكية.

## 3. قراءة هوية المرسل الحقيقية
إذا طلب شخص ما قراءة ملف سري، كيف نتأكد من هويته؟ 
في المرحلة الثالثة من بناء النظام، أضفنا استدعاءً صارماً لا يمكن تزويره:
```rust
// 🆕 اعرف PID المرسل الفعلي عبر SYS_GET_SENDER
let sender_pid = sys::get_sender();
```
هذه الدالة تستدعي النواة `Ring 0` لتخبرنا من هو مرسل الرسالة الحالية. البرامج الخبيثة لا يمكنها الكذب وتغيير الـ PID الخاص بها لأن النواة هي من يسجلها عتادياً!

## 4. موزع الطلبات (VFS_OPEN, VFS_READ)
عندما يستلم الخادم رسالة، يقوم بتحليل نوع الطلب (`req.kind()`) ويرد عليه:
* `VFS_OPEN`: يبحث عن الملف، ويولد رقماً فريداً (Handle) للمستخدم.
* `VFS_READ`: يقرأ البايتات من الملف بناءً على الرقم الفريد ويرسلها.
* `VFS_STAT`: يجيب على سؤال: كم حجم الملف؟ هل هو مجلد؟
"""

# 4. display_server.md
display_md = """# 🖼️ رسّام النظام: تشريح `services/display_server` (PID 3)

في أنظمة المايكروكيرنل، النواة بكامل عظمتها لا تعرف كيف ترسم حرف 'A' على الشاشة! هذه مهمة حصرية لخادم الشاشة. هو الوسيط الوحيد بين البرامج وشاشة المستخدم.

## 1. وضع البصمة الأولى
بعد التسجيل السريع لدى `init`، يقوم الرسام بإثبات مهارته فوراً:
```rust
vga::clear(COLOR_BLACK);
vga::print_at(0, 0, b"QOS - display_server active", COLOR_LGREEN, COLOR_BLACK);
```
هذا السطر يمسح كل شيء ويطبع رسالة خضراء. وهو إثبات بصري مباشر أن خادم الشاشة قد استحوذ على موارد العرض ويعمل بكفاءة.

## 2. استقبال الأوامر الصارمة
كيف يطلب برنامج كتابة كلمة؟ يرسل رسالة من نوع `DISP_PRINT`:
```rust
DISP_PRINT => {
    // 🛡️ تحقق أمني: هل يحاول البرنامج الرسم خارج الشاشة وتدمير الذاكرة؟
    if req.col() >= 80 || req.row() >= 25 {
        DisplayMsg::reply_nak() // رفض!
    } else {
        // إذا كانت الإحداثيات سليمة، ارسمها!
        vga::print_at(req.col(), req.row(), req.text(), req.fg(), req.bg());
        DisplayMsg::reply_ack() // نجاح!
    }
}
```

## 3. الحماية ضد الشلل
ماذا يحدث إذا انهار هذا الخادم؟
```rust
#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    sys::print("[disp] PANIC\\n");
    loop { sys::yield_now(); }
}
```
بدلاً من أن ينهار النظام كله (Kernel Panic) وتتوقف الأجهزة كما يحدث في الأنظمة القديمة، هذا الخادم فقط هو الذي يتوقف في حلقة استسلام، ويتنازل عن المعالج عبر `yield_now`، بينما يستمر `init` وبقية النظام في العمل بسلاسة!
"""

write_doc("index.md", index_md)
write_doc("init.md", init_md)
write_doc("vfs_server.md", vfs_md)
write_doc("display_server.md", display_md)

