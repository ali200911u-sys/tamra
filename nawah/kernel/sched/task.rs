/// # هيكل العملية (Task)
///
/// كل عملية في النواة الدقيقة لها:
/// - جدول صفحات خاص (cr3) — عزل أمني كامل
/// - مكدس نواة خاص — للانتقال Ring3→Ring0
/// - سياق معالج (CpuContext) — المسجلات المحفوظة
/// - منافذ IPC (ports) — صلاحيات التواصل

#[repr(C)]
pub struct CpuContext {
    pub r15: u64,
    pub r14: u64,
    pub r13: u64,
    pub r12: u64,
    pub rbx: u64,
    pub rbp: u64,
    pub rsp: u64,
    pub rflags: u64,
    pub rip: u64,
}

impl CpuContext {
    pub const fn zero() -> Self {
        CpuContext {
            r15: 0, r14: 0, r13: 0, r12: 0,
            rbx: 0, rbp: 0, rsp: 0, rflags: 0, rip: 0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskState {
    Ready,
    Running,
    Blocked,
    Exited,
    Dead,
}

/// 🔴 CVE-N5: منفذ IPC — صلاحية تواصل مع عملية محددة
///
/// بدل إرسال رسالة لأي PID، العملية تملك "منافذ" محددة.
/// كل منفذ يشير لـ slot عملية أخرى.
/// المنافذ تُمنح فقط من النواة — لا يمكن تزويرها.
pub const MAX_PORTS: usize = 8;

#[derive(Clone, Copy)]
pub struct IpcPort {
    pub target_slot: usize,    // slot العملية المستهدفة
    pub active: bool,          // هل المنفذ مفعّل
}

impl IpcPort {
    pub const fn empty() -> Self {
        IpcPort { target_slot: 0, active: false }
    }
}

pub struct Task {
    pub pid: u64,
    pub state: TaskState,
    pub cr3: u64,               // جدول صفحات خاص بالعملية
    pub kernel_stack_top: u64,  // أعلى مكدس النواة (→ TSS.rsp0 + percpu.kernel_rsp)
    pub context: CpuContext,
    pub ports: [IpcPort; MAX_PORTS], // 🔴 CVE-N5: منافذ IPC
    /// PID آخر مرسل استُقبلت منه رسالة عبر SYS_RECV
    /// يُحدَّث بواسطة set_last_sender() في معالج SYS_RECV
    /// يُقرأ بواسطة SYS_GET_SENDER=6 من Ring 3
    pub last_sender_pid: u64,
}
