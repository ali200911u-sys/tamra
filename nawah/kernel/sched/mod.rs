/// # جدولة العمليات (Scheduler) — Round-Robin
///
/// ## المكونات:
/// - قائمة عمليات ثابتة (MAX_TASKS)
/// - `tick()` يُستدعى من Timer IRQ → context switch
/// - `spawn_user_task()` ينشئ عملية Ring 3 جديدة
///
/// ## الأمان:
/// - كل عملية تحصل على مكدس نواة خاص (8KB)
/// - مكدس النواة يُصفّر عند الإنشاء (لمنع تسريب بيانات النواة)
/// - TSS.rsp0 وpercpu.kernel_rsp يُحدّثان عند كل context switch

pub mod task;
pub mod user_init;

use task::{Task, TaskState, CpuContext};
use crate::mm;
use crate::mm::vmm;
use crate::arch::x86_64::gdt;

/// الحد الأقصى للعمليات
const MAX_TASKS: usize = 16;

/// حجم مكدس النواة لكل عملية (8KB = صفحتين)
const KERNEL_STACK_PAGES: usize = 2;
const KERNEL_STACK_SIZE: usize = KERNEL_STACK_PAGES * 4096;

/// عنوان بداية مكدسات النواة الافتراضية
/// كل عملية تحصل على KERNEL_STACK_SIZE + 4096 (guard page)
const KERNEL_STACKS_BASE: u64 = 0x0000_0000_A000_0000; // 2.5GB

/// عنوان بداية صفحات كود المستخدم
const USER_CODE_BASE: u64 = 0x0000_0000_8000_0000; // 2GB

/// عنوان بداية مكدسات المستخدم
const USER_STACK_BASE: u64 = 0x0000_0000_9000_0000; // 2.25GB

extern "C" {
    fn context_switch(old_rsp_ptr: *mut u64, new_rsp: u64, new_cr3: u64, new_kstack: u64);
}

static mut TASKS: [Option<Task>; MAX_TASKS] = {
    const NONE: Option<Task> = None;
    [NONE; MAX_TASKS]
};

static mut CURRENT: usize = 0;
static mut NEXT_PID: u64 = 1;
static mut INITIALIZED: bool = false;
static mut TICK_COUNT: u64 = 0;

/// 🔴 CVE-N2: تتبع العناوين الفيزيائية لمكدسات النواة
/// كل kernel stack يُربط في كل CR3 جديد
static mut KSTACK_PHYS: [[u64; KERNEL_STACK_PAGES]; MAX_TASKS] = [[0; KERNEL_STACK_PAGES]; MAX_TASKS];

/// تهيئة الجدولة — تسجيل kernel_main كـ idle task (PID 0)
pub fn init() {
    unsafe {
        // kernel_main نفسه يصبح العملية 0 (idle)
        // context_switch يحتاج مكان يحفظ فيه RSP القديم
        TASKS[0] = Some(Task {
            pid: 0,
            state: TaskState::Running,
            cr3: mm::vmm::read_cr3(),
            kernel_stack_top: 0,
            context: CpuContext::zero(),
            ports: [task::IpcPort::empty(); task::MAX_PORTS],
            last_sender_pid: 0,
        });
        CURRENT = 0;
        INITIALIZED = true;
    }
}

/// عدد العمليات النشطة
pub fn task_count() -> usize {
    unsafe { TASKS.iter().filter(|t| t.is_some()).count() }
}

/// تغيير حالة العملية الحالية لـ Exited
pub unsafe fn exit_current_task() {
    if let Some(ref mut t) = TASKS[CURRENT] {
        t.state = TaskState::Exited;
    }
}

/// تبديل فوري للعملية التالية (بدون انتظار Timer)
pub unsafe fn yield_now() {
    tick();
}

/// حظر العملية الحالية (Blocked — تنتظر رسالة IPC)
pub unsafe fn block_current_task() {
    if let Some(ref mut t) = TASKS[CURRENT] {
        t.state = TaskState::Blocked;
    }
}

/// إيقاظ عملية محظورة (بعد وصول رسالة IPC)
pub unsafe fn wake_task(slot: usize) {
    if let Some(ref mut t) = TASKS[slot] {
        if t.state == TaskState::Blocked {
            t.state = TaskState::Ready;
        }
    }
}

/// البحث عن slot عملية بـ PID معين
pub unsafe fn find_task_slot(pid: u64) -> Option<usize> {
    TASKS.iter().position(|t| {
        t.as_ref().map_or(false, |task| task.pid == pid)
    })
}

/// PID العملية الحالية
pub unsafe fn current_pid() -> u64 {
    TASKS[CURRENT].as_ref().map_or(0, |t| t.pid)
}

/// slot العملية الحالية
pub unsafe fn current_slot() -> usize {
    CURRENT
}

/// عنوان كود المستخدم للـ slot التالي المتاح
pub fn next_user_code_virt() -> u64 {
    let slot = unsafe { TASKS.iter().position(|t| t.is_none()).unwrap_or(0) };
    USER_CODE_BASE + (slot as u64) * 0x10000
}

/// إنشاء عملية User Space جديدة
///
/// ## الخطوات:
/// 1. تخصيص مكدس نواة (8KB) مع تصفير (أمان)
/// 2. تخصيص صفحة كود مستخدم + صفحة مكدس مستخدم
/// 3. كتابة الكود الآلي في صفحة الكود
/// 4. إعداد مكدس النواة ليبدو كأن context_switch حفظ فيه
pub unsafe fn spawn_user_task(
    raw_code: &[u8],
) -> Result<u64, &'static str> {
    let slot = TASKS.iter().position(|t| t.is_none())
        .ok_or("sched: no free task slots")?;

    let pid = NEXT_PID;

    // 🔴 CVE-N2: فضاء عناوين مستقل لكل عملية
    let proc_cr3 = vmm::create_user_address_space()?;

    // ── مكدس النواة ──────────────────────────────────────
    let kstack_base = KERNEL_STACKS_BASE + (slot as u64) * (KERNEL_STACK_SIZE as u64 + 4096);

    for i in 0..KERNEL_STACK_PAGES {
        let page_virt = kstack_base + 4096 + (i as u64 * 4096);
        let page_phys = mm::alloc_frame().ok_or("sched: no frame for kstack")?;
        KSTACK_PHYS[slot][i] = page_phys;
        // ربط في جدول boot
        vmm::map_page(page_virt, page_phys, vmm::PTE_WRITABLE)?;
        // ربط في جدول العملية الحالية
        vmm::map_page_in(proc_cr3, page_virt, page_phys, vmm::PTE_WRITABLE)?;
        core::ptr::write_bytes(page_phys as *mut u8, 0, 4096);
    }
    let kstack_top = kstack_base + 4096 + KERNEL_STACK_SIZE as u64;

    // 🔴 CVE-N2: ربط كل مكدسات النواة الموجودة في CR3 الجديد
    // وربط مكدس النواة الجديد في كل CR3 موجود
    for s in 0..MAX_TASKS {
        if s == slot { continue; }
        if let Some(ref t) = TASKS[s] {
            // ربط مكدس العملية s في CR3 الجديد
            let other_base = KERNEL_STACKS_BASE + (s as u64) * (KERNEL_STACK_SIZE as u64 + 4096);
            for i in 0..KERNEL_STACK_PAGES {
                let virt = other_base + 4096 + (i as u64 * 4096);
                let phys = KSTACK_PHYS[s][i];
                if phys != 0 {
                    let _ = vmm::map_page_in(proc_cr3, virt, phys, vmm::PTE_WRITABLE);
                }
            }
            // ربط مكدس النواة الجديد في CR3 العملية الأخرى
            for i in 0..KERNEL_STACK_PAGES {
                let virt = kstack_base + 4096 + (i as u64 * 4096);
                let phys = KSTACK_PHYS[slot][i];
                let _ = vmm::map_page_in(t.cr3, virt, phys, vmm::PTE_WRITABLE);
            }
        }
    }

    // ── صفحات المستخدم (تُربط فقط في جدول العملية!) ──
    let user_code_virt = USER_CODE_BASE + (slot as u64) * 0x10000;
    let user_stack_virt = USER_STACK_BASE + (slot as u64) * 0x10000;

    let code_phys = mm::alloc_frame().ok_or("sched: no frame for user code")?;
    let stack_phys = mm::alloc_frame().ok_or("sched: no frame for user stack")?;

    let code_flags = vmm::PTE_USER;
    let stack_flags = vmm::PTE_WRITABLE | vmm::PTE_USER | vmm::PTE_NO_EXEC;

    // 🔴 CVE-N2: صفحات المستخدم تُربط فقط في جدول العملية — لا في boot!
    vmm::map_page_in(proc_cr3, user_code_virt, code_phys, code_flags)?;
    vmm::map_page_in(proc_cr3, user_stack_virt, stack_phys, stack_flags)?;

    // كتابة الكود مباشرة
    core::ptr::write_bytes(code_phys as *mut u8, 0, 4096);
    core::ptr::copy_nonoverlapping(raw_code.as_ptr(), code_phys as *mut u8, raw_code.len());

    let user_stack_top = user_stack_virt + 4096;

    // ── إعداد مكدس النواة (fake context_switch frame) ──
    // ترتيب context_switch.asm عند الاستعادة:
    //   popfq → pop r15 → r14 → r13 → r12 → rbp → rbx → ret
    //
    // يعني المكدس (من أسفل/lowest addr للأعلى):
    //   [rsp+0]  RFLAGS  ← popfq
    //   [rsp+8]  r15
    //   [rsp+16] r14
    //   [rsp+24] r13 = user RSP
    //   [rsp+32] r12 = user RIP
    //   [rsp+40] rbp
    //   [rsp+48] rbx
    //   [rsp+56] return address  ← ret

    let sp = kstack_top as *mut u64;

    // نكتب من الأعلى (أعلى عنوان) للأسفل
    sp.sub(1).write_volatile(enter_usermode as u64); // [top-8]  = ret addr
    sp.sub(2).write_volatile(0);                     // [top-16] = rbx
    sp.sub(3).write_volatile(0);                     // [top-24] = rbp
    sp.sub(4).write_volatile(user_code_virt);         // [top-32] = r12 = user RIP
    sp.sub(5).write_volatile(user_stack_top);         // [top-40] = r13 = user RSP
    sp.sub(6).write_volatile(0);                     // [top-48] = r14
    sp.sub(7).write_volatile(0);                     // [top-56] = r15
    sp.sub(8).write_volatile(0x202);                 // [top-64] = RFLAGS (IF=1)

    let saved_rsp = kstack_top - 64; // 8 * 8 bytes

    TASKS[slot] = Some(Task {
        pid,
        state: TaskState::Ready,
        cr3: proc_cr3,
        kernel_stack_top: kstack_top,
        context: CpuContext {
            rsp: saved_rsp,
            ..CpuContext::zero()
        },
        ports: [task::IpcPort::empty(); task::MAX_PORTS], // 🔴 CVE-N5
        last_sender_pid: 0,
    });

    NEXT_PID += 1;
    Ok(pid)
}

/// 🔴 CVE-N5: منح صلاحية IPC — فقط النواة تستطيع ذلك
///
/// `granter_slot`: slot العملية التي تُمنح الصلاحية
/// `port_index`: رقم المنفذ (0..MAX_PORTS)
/// `target_slot`: slot العملية المستهدفة
pub unsafe fn grant_port(granter_slot: usize, port_index: usize, target_slot: usize) -> bool {
    if port_index >= task::MAX_PORTS { return false; }
    if let Some(ref mut t) = TASKS[granter_slot] {
        t.ports[port_index] = task::IpcPort { target_slot, active: true };
        true
    } else {
        false
    }
}

/// 🔴 CVE-N5: تحليل منفذ IPC → slot فعلي
///
/// يُستدعى من SYS_SEND بدل raw PID
pub unsafe fn resolve_port(sender_slot: usize, port_index: usize) -> Option<usize> {
    if port_index >= task::MAX_PORTS { return None; }
    if let Some(ref t) = TASKS[sender_slot] {
        let port = &t.ports[port_index];
        if port.active { Some(port.target_slot) } else { None }
    } else {
        None
    }
}

/// حفظ PID آخر مرسل في بنية العملية — يُستدعى من SYS_RECV بعد pop
pub unsafe fn set_last_sender(slot: usize, sender_pid: u64) {
    if let Some(ref mut task) = TASKS[slot] {
        task.last_sender_pid = sender_pid;
    }
}

/// جلب PID آخر مرسل لعملية في slot معين — يُقرأ عبر SYS_GET_SENDER
pub unsafe fn get_last_sender(slot: usize) -> u64 {
    match TASKS[slot] {
        Some(ref task) => task.last_sender_pid,
        None => 0,
    }
}

/// منح قناة IPC ثنائية بين init والخدمة المنشأة حديثاً.
///
/// - Port 0 في الخدمة الجديدة (slot_b) محجوز دائماً للتواصل مع init (slot_a).
/// - init تحصل على أول منفذ فارغ يشير للخدمة الجديدة.
///
/// 🔴 تُستدعى حصراً من الكيرنل عقب spawn ناجح — لا تستدعها من Ring 3.
pub unsafe fn kernel_grant_port_pair(slot_a: usize, slot_b: usize) {
    // slot_a (init) ← أول منفذ فارغ يشير لـ slot_b
    if let Some(ref mut task_a) = TASKS[slot_a] {
        for port in task_a.ports.iter_mut() {
            if !port.active {
                *port = task::IpcPort { target_slot: slot_b, active: true };
                break;
            }
        }
    }
    // Port 0 في slot_b محجوز دائماً لـ init (slot_a)
    if let Some(ref mut task_b) = TASKS[slot_b] {
        task_b.ports[0] = task::IpcPort { target_slot: slot_a, active: true };
    }
}

/// 🆕 إنشاء عملية من ملف ELF64
pub unsafe fn spawn_from_elf(elf_data: &[u8]) -> Result<u64, &'static str> {
    use crate::elf;
    let info = elf::parse_elf64(elf_data)?;

    let slot = TASKS.iter().position(|t| t.is_none())
        .ok_or("sched: no free task slots")?;
    let pid = NEXT_PID;
    let proc_cr3 = vmm::create_user_address_space()?;

    // مكدس النواة
    let kstack_base = KERNEL_STACKS_BASE + (slot as u64) * (KERNEL_STACK_SIZE as u64 + 4096);
    for i in 0..KERNEL_STACK_PAGES {
        let page_virt = kstack_base + 4096 + (i as u64 * 4096);
        let page_phys = mm::alloc_frame().ok_or("sched: no frame for kstack")?;
        KSTACK_PHYS[slot][i] = page_phys;
        vmm::map_page(page_virt, page_phys, vmm::PTE_WRITABLE)?;
        vmm::map_page_in(proc_cr3, page_virt, page_phys, vmm::PTE_WRITABLE)?;
        core::ptr::write_bytes(page_phys as *mut u8, 0, 4096);
    }
    let kstack_top = kstack_base + 4096 + KERNEL_STACK_SIZE as u64;

    // cross-map kernel stacks
    for s in 0..MAX_TASKS {
        if s == slot { continue; }
        if let Some(ref t) = TASKS[s] {
            let ob = KERNEL_STACKS_BASE + (s as u64) * (KERNEL_STACK_SIZE as u64 + 4096);
            for i in 0..KERNEL_STACK_PAGES {
                let phys = KSTACK_PHYS[s][i];
                if phys != 0 { let _ = vmm::map_page_in(proc_cr3, ob + 4096 + (i as u64 * 4096), phys, vmm::PTE_WRITABLE); }
            }
            for i in 0..KERNEL_STACK_PAGES {
                let _ = vmm::map_page_in(t.cr3, kstack_base + 4096 + (i as u64 * 4096), KSTACK_PHYS[slot][i], vmm::PTE_WRITABLE);
            }
        }
    }

    // تحميل قطع ELF
    for seg_i in 0..info.segment_count {
        let seg = &info.segments[seg_i];
        if seg.mem_size == 0 { continue; }
        let flags = if seg.executable { vmm::PTE_USER }
                    else if seg.writable { vmm::PTE_WRITABLE | vmm::PTE_USER | vmm::PTE_NO_EXEC }
                    else { vmm::PTE_USER | vmm::PTE_NO_EXEC };

        let start_page = seg.vaddr & !0xFFF;
        let end_page = (seg.vaddr + seg.mem_size + 0xFFF) & !0xFFF;
        let page_count = ((end_page - start_page) / 4096) as usize;

        for p in 0..page_count {
            let page_virt = start_page + (p as u64 * 4096);
            let page_phys = mm::alloc_frame().ok_or("sched: no frame for ELF")?;
            core::ptr::write_bytes(page_phys as *mut u8, 0, 4096);

            // نسخ البيانات من ELF
            let ps = page_virt;
            let pe = page_virt + 4096;
            let ds = seg.vaddr;
            let de = seg.vaddr + seg.file_size;
            if pe > ds && ps < de {
                let cs = if ds > ps { ds } else { ps };
                let ce = if de < pe { de } else { pe };
                let src_off = (seg.file_offset + (cs - seg.vaddr)) as usize;
                let dst_off = (cs - ps) as usize;
                let len = (ce - cs) as usize;
                if src_off + len <= elf_data.len() {
                    core::ptr::copy_nonoverlapping(
                        elf_data.as_ptr().add(src_off),
                        (page_phys as *mut u8).add(dst_off), len);
                }
            }
            vmm::map_page_in(proc_cr3, page_virt, page_phys, flags)?;
        }
    }

    // مكدس المستخدم
    let user_stack_virt = USER_STACK_BASE + (slot as u64) * 0x10000;
    let stack_phys = mm::alloc_frame().ok_or("sched: no frame for user stack")?;
    core::ptr::write_bytes(stack_phys as *mut u8, 0, 4096);
    vmm::map_page_in(proc_cr3, user_stack_virt, stack_phys,
                     vmm::PTE_WRITABLE | vmm::PTE_USER | vmm::PTE_NO_EXEC)?;

    // fake context_switch frame
    let sp = kstack_top as *mut u64;
    sp.sub(1).write_volatile(enter_usermode as u64);
    sp.sub(2).write_volatile(0);
    sp.sub(3).write_volatile(0);
    sp.sub(4).write_volatile(info.entry_point);     // r12 = ELF entry
    sp.sub(5).write_volatile(user_stack_virt + 4096); // r13 = user RSP
    sp.sub(6).write_volatile(0);
    sp.sub(7).write_volatile(0);
    sp.sub(8).write_volatile(0x202);
    let saved_rsp = kstack_top - 64;

    TASKS[slot] = Some(Task {
        pid, state: TaskState::Ready, cr3: proc_cr3,
        kernel_stack_top: kstack_top,
        context: CpuContext { rsp: saved_rsp, ..CpuContext::zero() },
        ports: [task::IpcPort::empty(); task::MAX_PORTS],
        last_sender_pid: 0,
    });
    NEXT_PID += 1;
    Ok(pid)
}

/// Trampoline: يُستدعى من context_switch عند أول تشغيل لعملية جديدة
/// r12 = user RIP, r13 = user RSP (محفوظة من spawn)
#[unsafe(naked)]
unsafe extern "C" fn enter_usermode() -> ! {
    core::arch::naked_asm!(
        // iretq frame
        "push 0x1B",         // SS = USER_DS (0x18 | 3)
        "push r13",          // RSP (user stack)
        "push 0x202",        // RFLAGS (IF=1)
        "push 0x23",         // CS = USER_CS (0x20 | 3)
        "push r12",          // RIP (user entry)
        "iretq",
    );
}

/// مقاطعة التايمر — Round-Robin scheduler
pub unsafe fn tick() {
    TICK_COUNT += 1;

    if !INITIALIZED { return; }

    // البحث عن العملية التالية (Round-Robin)
    let count = TASKS.len();
    let mut next = (CURRENT + 1) % count;
    let start = next;

    loop {
        if let Some(ref task) = TASKS[next] {
            if task.state == TaskState::Ready || task.state == TaskState::Running {
                break;
            }
        }
        next = (next + 1) % count;
        if next == start {
            return; // لا عمليات جاهزة
        }
    }

    if next == CURRENT { return; } // نفس العملية

    let old = CURRENT;
    CURRENT = next;

    // تحديث حالات العمليات
    if let Some(ref mut t) = TASKS[old] {
        if t.state == TaskState::Running { t.state = TaskState::Ready; }
    }
    if let Some(ref mut t) = TASKS[next] {
        t.state = TaskState::Running;
    }

    // استخراج القيم المطلوبة (لتجنب مشاكل borrow)
    let new_rsp = TASKS[next].as_ref().unwrap().context.rsp;
    let new_cr3 = TASKS[next].as_ref().unwrap().cr3;
    let new_kstack = TASKS[next].as_ref().unwrap().kernel_stack_top;

    // 🔴 تحديث TSS.rsp0 — حرج! بدونه المقاطعة التالية تستخدم مكدس خاطئ
    if new_kstack != 0 {
        gdt::set_tss_rsp0(new_kstack);
    }

    // 🔴 تحديث percpu.kernel_rsp — حرج! بدونه syscall يستخدم مكدس خاطئ
    if new_kstack != 0 {
        core::arch::asm!(
            "mov gs:[0], {}",
            in(reg) new_kstack,
            options(nostack, preserves_flags)
        );
    }

    // مؤشر لحفظ RSP القديم
    let old_rsp_ptr = &mut TASKS[old].as_mut().unwrap().context.rsp as *mut u64;

    context_switch(old_rsp_ptr, new_rsp, new_cr3, new_kstack);
}
