/// # نظام الاتصال بين العمليات (IPC) + معالج Syscalls
///
/// ## أمان Syscall:
/// كل مؤشر من Ring 3 يمر عبر validate_user_buffer() قبل أي قراءة/كتابة.
/// هذا يمنع:
/// - قراءة ذاكرة النواة (Information Leak)
/// - الكتابة على ذاكرة النواة (Privilege Escalation)
/// - Integer overflow في حساب النطاق

use core::sync::atomic::{AtomicUsize, Ordering};
use crate::mm::vmm;

pub const SYS_EXIT:       u64 = 0;
pub const SYS_WRITE:      u64 = 1;
pub const SYS_SEND:       u64 = 2;
pub const SYS_RECV:       u64 = 3;
pub const SYS_YIELD:      u64 = 4;
pub const SYS_SPAWN:      u64 = 5;
pub const SYS_GET_SENDER: u64 = 6;
pub const SYS_DRAW:       u64 = 7;
pub const SYS_READ_KEY:   u64 = 8;

const MAX_MSG_LEN: usize = 256;
const MAX_TASKS: usize = 16;
const MAILBOX_QUEUE_SIZE: usize = 4;

/// رسالة IPC واحدة
#[derive(Clone, Copy)]
struct IpcMessage {
    data: [u8; MAX_MSG_LEN],
    len: usize,
    sender_pid: u64,
}

impl IpcMessage {
    const fn empty() -> Self {
        IpcMessage { data: [0; MAX_MSG_LEN], len: 0, sender_pid: 0 }
    }
}

/// 🔴 CVE-N4 fix: طابور رسائل بدل رسالة واحدة
struct Mailbox {
    queue: [IpcMessage; MAILBOX_QUEUE_SIZE],
    head: usize,  // موقع القراءة
    count: usize,  // عدد الرسائل المنتظرة
}

impl Mailbox {
    const fn empty() -> Self {
        Mailbox {
            queue: [IpcMessage::empty(); MAILBOX_QUEUE_SIZE],
            head: 0,
            count: 0,
        }
    }

    fn is_full(&self) -> bool { self.count >= MAILBOX_QUEUE_SIZE }
    fn is_empty(&self) -> bool { self.count == 0 }

    fn push(&mut self, msg: IpcMessage) -> bool {
        if self.is_full() { return false; }
        let tail = (self.head + self.count) % MAILBOX_QUEUE_SIZE;
        self.queue[tail] = msg;
        self.count += 1;
        true
    }

    fn pop(&mut self) -> Option<IpcMessage> {
        if self.is_empty() { return None; }
        let msg = self.queue[self.head];
        self.head = (self.head + 1) % MAILBOX_QUEUE_SIZE;
        self.count -= 1;
        Some(msg)
    }
}

static mut MAILBOXES: [Mailbox; MAX_TASKS] = {
    const EMPTY: Mailbox = Mailbox::empty();
    [EMPTY; MAX_TASKS]
};

static VGA_CURSOR: AtomicUsize = AtomicUsize::new(0);

pub fn set_cursor(pos: usize) {
    VGA_CURSOR.store(pos, Ordering::Relaxed);
}

#[no_mangle]
pub extern "C" fn syscall_dispatch(num: u64, arg1: u64, arg2: u64, arg3: u64) -> u64 {
    match num {
        SYS_EXIT => {
            let exit_code = arg1;
            unsafe {
                sys_write_internal(b"[exit:");
                if exit_code == 0 { sys_write_internal(b"0"); }
                sys_write_internal(b"]\n");
                crate::sched::exit_current_task();
                crate::sched::yield_now();
            }
            loop { unsafe { core::arch::asm!("sti", "hlt"); } }
        }

        SYS_WRITE => {
            let ptr = arg1;
            let len = arg2 as usize;

            // 🔴 أمان: حد أقصى + تحقق من نطاق العنوان
            if len > 4096 { return u64::MAX; }
            if !vmm::validate_user_buffer(ptr, len) {
                return u64::MAX; // 🛑 رفض: عنوان خارج مساحة المستخدم
            }

            unsafe {
                let slice = core::slice::from_raw_parts(ptr as *const u8, len);
                sys_write_internal(slice);
            }
            0
        }

        SYS_SEND => {
            // 🔴 CVE-N5: arg1 = port_index (ليس PID!)
            let port_index = arg1 as usize;
            let msg_ptr = arg2;
            let msg_len = arg3 as usize;

            if msg_len > MAX_MSG_LEN { return u64::MAX; }

            if !vmm::validate_user_buffer(msg_ptr, msg_len) {
                return u64::MAX;
            }

            // 🔴 CVE-N5: تحليل المنفذ → slot فعلي (بدل raw PID)
            let sender_slot = unsafe { crate::sched::current_slot() };
            let dest_slot = unsafe { crate::sched::resolve_port(sender_slot, port_index) };
            if dest_slot.is_none() { return u64::MAX - 1; } // لا صلاحية!
            let dest_slot = dest_slot.unwrap();

            unsafe {
                let sender_pid = crate::sched::current_pid();
                let mb = &mut MAILBOXES[dest_slot];
                if mb.is_full() { return u64::MAX - 2; }

                let src = core::slice::from_raw_parts(msg_ptr as *const u8, msg_len);
                let mut msg = IpcMessage::empty();
                msg.data[..msg_len].copy_from_slice(src);
                msg.len = msg_len;
                msg.sender_pid = sender_pid;
                mb.push(msg);

                crate::sched::wake_task(dest_slot);
            }
            0
        }

        SYS_RECV => {
            let buf_ptr = arg1;
            let buf_len = arg2 as usize;

            // 🔴 أمان: تحقق من نطاق عنوان الاستقبال
            if !vmm::validate_user_buffer(buf_ptr, buf_len) {
                return u64::MAX; // 🛑 رفض: عنوان خارج مساحة المستخدم
            }

            unsafe {
                let my_slot = crate::sched::current_slot();
                loop {
                    let mb = &mut MAILBOXES[my_slot];
                    if let Some(msg) = mb.pop() {
                        let copy_len = msg.len.min(buf_len);
                        let dst = core::slice::from_raw_parts_mut(buf_ptr as *mut u8, copy_len);
                        dst.copy_from_slice(&msg.data[..copy_len]);
                        // 🆕 حفظ PID المرسل — يُقرأ لاحقاً عبر SYS_GET_SENDER
                        crate::sched::set_last_sender(my_slot, msg.sender_pid);
                        return msg.len as u64;
                    }
                    crate::sched::block_current_task();
                    crate::sched::yield_now();
                }
            }
        }

        SYS_SPAWN => {
            let elf_ptr = arg1;
            let elf_len = arg2 as usize;

            // 🔴 Spawn Privilege: فقط PID 1 (init) يستطيع إطلاق عمليات
            // TODO: استبدال بـ Capability Token في مرحلة لاحقة
            let caller_pid = unsafe { crate::sched::current_pid() }; // sched/mod.rs:115
            if caller_pid != 1 {
                return u64::MAX - 2; // EPERM
            }

            if elf_len == 0 || elf_len > 4 * 1024 * 1024 { return u64::MAX; }
            if !vmm::validate_user_buffer(elf_ptr, elf_len) { return u64::MAX; }

            let elf_slice = unsafe {
                core::slice::from_raw_parts(elf_ptr as *const u8, elf_len)
            };

            match unsafe { crate::sched::spawn_from_elf(elf_slice) } { // sched/mod.rs:279 → Ok(pid)
                Ok(new_pid) => {
                    let init_slot = unsafe { crate::sched::current_slot() }; // sched/mod.rs:120
                    if let Some(new_slot) = unsafe { crate::sched::find_task_slot(new_pid) } { // sched/mod.rs:108
                        unsafe { crate::sched::kernel_grant_port_pair(init_slot, new_slot); }
                    }
                    new_pid // PID حقيقي، لا slot
                }
                Err(_) => u64::MAX,
            }
        }

        SYS_GET_SENDER => {
            // يُعيد PID آخر مرسل استُقبلت منه رسالة لهذه العملية
            // 0 = لم تُستقبل أي رسالة بعد
            let my_slot = unsafe { crate::sched::current_slot() };
            unsafe { crate::sched::get_last_sender(my_slot) }
        }

        SYS_DRAW => {
            // رسم حرف واحد على VGA بموضع وألوان محددة
            // arg3 = packed: bits[7:0]=ch, bits[15:8]=attr=(bg<<4|fg)
            // القرار المحسوم: 3 معاملات فقط — لا تغيير لتوقيع syscall_dispatch
            let col    = arg1 as usize;
            let row    = arg2 as usize;
            let packed = arg3;
            let ch     = (packed & 0xFF) as u8;
            let attr   = ((packed >> 8) & 0xFF) as u8;

            // تحقق من حدود VGA (80×25)
            if col >= 80 || row >= 25 { return u64::MAX; }

            unsafe {
                let vga = 0xb8000 as *mut u8;
                let pos = (row * 80 + col) * 2;
                *vga.add(pos)     = ch;
                *vga.add(pos + 1) = attr;
            }
            0
        }

        SYS_READ_KEY => {
            // Boot buffer flush: غير منفّذ حالياً — راجع تحت QEMU؛ مرجعه بجدول الدَّين التقني

            // ── تحقق من جاهزية البيانات ─────────────────────────────
            let status: u8 = unsafe {
                let val: u8;
                core::arch::asm!("in al, 0x64", out("al") val, options(nomem, nostack));
                val
            };

            // bit0 = output buffer full (لازم يكون 1 قبل القراءة)
            if status & 0x01 == 0 {
                return 0; // لا يوجد بيانات — non-blocking
            }

            // bit5 = AUX data flag: 1 = بيانات ماوس PS/2، 0 = بيانات كيبورد
            // ⚠️ QEMU يُشغّل PS/2 mouse افتراضياً — بدون هذا الفحص، بيانات الماوس
            // تُفسَّر كـ scancodes وتنتج حروفاً عشوائية على الشاشة
            if status & 0x20 != 0 {
                // استهلاك تدريجي مقصود: بايت واحد لكل استدعاء
                // حزمة الماوس PS/2 = 3 بايتات → 3 دورات polling للإفراغ الكامل
                let _discard: u8 = unsafe {
                    let val: u8;
                    core::arch::asm!("in al, 0x60", out("al") val, options(nomem, nostack));
                    val
                };
                return 0; // بيانات ماوس — تجاهل (Phase 6+: mouse_server)
            }

            // ── قراءة scancode من الكيبورد ───────────────────────────
            let scancode: u8 = unsafe {
                let val: u8;
                core::arch::asm!("in al, 0x60", out("al") val, options(nomem, nostack));
                val
            };

            // tech debt: scancode 0x00 = PS/2 buffer overrun — يُعامَل كـ "لا بيانات"
            scancode as u64
        }

        _ => u64::MAX,
    }
}

unsafe fn sys_write_internal(data: &[u8]) {
    let vga = 0xb8000 as *mut u8;
    let mut pos = VGA_CURSOR.load(Ordering::Relaxed);
    for &ch in data {
        if ch == b'\n' {
            pos = ((pos / 80) + 1) * 80;
        } else {
            *vga.add(pos * 2) = ch;
            *vga.add(pos * 2 + 1) = 0x0F;
            pos += 1;
        }
        if pos >= 2000 { pos = 0; }
    }
    VGA_CURSOR.store(pos, Ordering::Relaxed);
}
