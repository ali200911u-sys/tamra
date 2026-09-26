import os

DOCS_DIR = "docs/src/docs/structure/kernel/sched"

def write_doc(path, content):
    full_path = os.path.join(DOCS_DIR, path)
    os.makedirs(os.path.dirname(full_path), exist_ok=True)
    with open(full_path, "w", encoding="utf-8") as f:
        f.write(content)

# 1. sched/mod.rs (Scheduler)
sched_mod_rs = """# ⏱️ المجدول وإدارة العمليات `sched/mod.rs`

مرحباً بك في المجدول (Scheduler). هذا هو "المدير التنفيذي" للنواة، حيث يتم تحديد من يعمل، ومن يتوقف، وكيف ننتقل بين البرامج بدون أن يشعر المستخدم!

## 1. التبديل بين المهام (Context Switch)
عندما يرسل المؤقت الزمني `PIT` مقاطعة (Interrupt)، يتم استدعاء دالة `schedule()`.
مهمة هذه الدالة هي إيقاف البرنامج الحالي وحفظ حالة المعالج (المسجلات)، ثم تحميل حالة برنامج آخر.

```rust
// دالة الـ Context Switch (مكتوبة جزئياً بالأسمبلي)
// تأخذ مؤشراً لسياق البرنامج الحالي (لحفظه)، ومؤشراً لسياق البرنامج القادم (لتحميله)
unsafe fn switch_context(old_ctx: *mut CpuContext, new_ctx: *const CpuContext);
```

كيف تبدو مصفوفة المهام؟
```rust
static mut TASKS: [Option<Task>; MAX_TASKS] = [None, None, ...];
static mut CURRENT_TASK: usize = 0;
```
المجدول في دجلة يستخدم خوارزمية **Round-Robin**. يبحث في المصفوفة عن البرنامج التالي الذي تكون حالته `Ready`، ويقوم بالتبديل إليه!

## 2. تحميل برامج الـ ELF `spawn_from_elf`
عندما طلبنا من النواة في `lib.rs` تشغيل خادم مثل `vfs_server`، استدعينا هذه الدالة.
هذه الدالة تفعل الآتي:
1. تقوم بتحليل هيكل الـ ELF (وهو الصيغة القياسية للبرامج في Linux ودجلة).
2. تستخدم `vmm::create_user_address_space` لإنشاء ذاكرة معزولة.
3. تنسخ الكود البرمجي من الـ ELF إلى الذاكرة المعزولة.
4. تحدد `TaskState::Ready` وتضعه في المصفوفة.

## 3. منح منافذ الـ IPC (Capability-based Security)
هذا هو السر الأمني (CVE-N5). البرامج في دجلة لا تستطيع إرسال رسائل لأي برنامج آخر بشكل عشوائي!
```rust
pub unsafe fn kernel_grant_port_pair(slot_a: usize, slot_b: usize) {
    // تبحث عن أول منفذ فارغ في A وتربطه بـ B
    // تبحث عن أول منفذ فارغ في B وتربطه بـ A
}
```
بهذه الطريقة، خادم الشاشة `display_server` وخادم الملفات يتحدثان فقط مع البرامج التي صرحت النواة لها بالتواصل.
"""

# 2. sched/task.rs (Task Struct)
sched_task_rs = """# 📋 هيكل العملية `sched/task.rs`

ما هو "البرنامج" بالنسبة لنواة دجلة؟ النواة لا تعرف شيئاً اسمه "لعبة" أو "متصفح"، النواة تعرف هيكل بيانات يسمى `Task`.

## 1. سياق المعالج `CpuContext`
لكي نوقف برنامجاً مؤقتاً، يجب أن نصوّر (Snapshot) وضع المعالج بالكامل:
```rust
#[repr(C)]
pub struct CpuContext {
    pub r15: u64,
    // ... بقية المسجلات ...
    pub rsp: u64, // أين وصل المكدس؟
    pub rip: u64, // أين وصل تنفيذ الكود؟
}
```
عندما يحين دور البرنامج مجدداً، نقوم باسترجاع هذه المسجلات وكأن شيئاً لم يكن!

## 2. حالات العملية `TaskState`
```rust
pub enum TaskState {
    Ready,   // جاهز للعمل ينتظر دوره
    Running, // يعمل الآن على المعالج
    Blocked, // نائم (ينتظر رسالة IPC أو إدخال)
    Dead,    // انتهى
}
```
> 💡 **ملاحظة:** إذا حاول برنامج قراءة رسالة `SYS_RECV` ولم تكن هناك رسالة، المجدول يغير حالته إلى `Blocked` فورا! ولا يعود للعمل إلا إذا وصلته رسالة، مما يوفر طاقة المعالج (CPU Cycles).

## 3. هيكل الـ `Task` الكامل
```rust
pub struct Task {
    pub pid: u64,
    pub state: TaskState,
    pub cr3: u64,               // جدول الصفحات المعزول (السر الأمني!)
    pub kernel_stack_top: u64,  // المكدس الخاص به عند طلب النظام
    pub context: CpuContext,    // المسجلات
    pub ports: [IpcPort; 8],    // قنوات التواصل المسموحة
    pub last_sender_pid: u64,   // من أرسل له آخر رسالة؟
}
```
كما ترى، كل عملية في دجلة هي كبسولة معزولة بالكامل عتادياً وبرمجياً.
"""

# 3. sched/user_init.rs (Historical User Space Init)
sched_user_init_rs = """# ⏳ ذكريات الماضي `sched/user_init.rs`

هذا الملف يعتبر "أثراً تاريخياً" في مسيرة بناء نظام دجلة (Milestone 05).
اليوم، النظام يقرأ البرامج الحقيقية بصيغة `ELF`، ولكن في الماضي، كيف قمنا باختبار الـ Ring 3 لأول مرة؟

## القفز المباشر (The Iretq Jump)
الطريقة الوحيدة للانتقال من النواة (Ring 0) إلى المستخدم (Ring 3) هي خداع المعالج.
نقوم بترتيب مسجلات معينة على المكدس (Stack) كأننا كنا في وضع المستخدم وقُطِعنا، ثم ننادي تعليمة العودة من المقاطعة `iretq`:

```rust
unsafe fn jump_to_ring3(entry: u64, user_stack: u64) -> ! {
    core::arch::asm!(
        "push {ss}",       // مقطع بيانات المستخدم (Ring 3)
        "push {rsp_user}", // مكدس المستخدم
        "push {rflags}",   // تفعيل المقاطعات IF=1
        "push {cs}",       // مقطع كود المستخدم (Ring 3)
        "push {rip_user}", // عنوان الكود الذي سنبدأ منه
        "iretq",           // "عد" إلى وضع المستخدم!
        // ...
    );
}
```
## حقن كود الأسمبلي المباشر (Machine Code Injection)
في ذلك الوقت، لم نكن نملك محمل ملفات (Loader)، فقمنا بكتابة أوامر الأسمبلي يدوياً بالـ Hex!
```rust
let code: &[u8] = &[
    // mov rax, 1 (SYS_WRITE)
    0x48, 0xC7, 0xC0, 0x01, 0x00, 0x00, 0x00,
    // ...
    // syscall
    0x0F, 0x05,
];
core::ptr::copy_nonoverlapping(code.as_ptr(), base, code.len());
```
هذا الملف يوثق لحظة عبقرية في بناء النظام: أول قفزة ناجحة نحو فضاء المستخدم الأمن!
"""

write_doc("mod.rs.md", sched_mod_rs)
write_doc("task.rs.md", sched_task_rs)
write_doc("user_init.rs.md", sched_user_init_rs)

