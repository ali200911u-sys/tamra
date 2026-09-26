#![no_std]
#![no_main]

mod protocol;
mod ramfs;
mod handles;

use nawah_api as sys;
use protocol::{
    VfsMsg, MSG_SIZE,
    MSG_REGISTER,
    VFS_OPEN, VFS_READ, VFS_STAT, VFS_LIST, VFS_CLOSE,
    VFS_ACK, VFS_ERR_NOTFOUND, VFS_ERR_PERM, VFS_ERR_FULL,
};

#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
    sys::print("[vfs] Dijlah VFS Server Active\n");

    // ═══════════════════════════════════════════════════════════════════
    // خطوة 1: التسجيل مع init عبر ports[0]
    //
    // ports[0] → init مضمون بـ kernel_grant_port_pair في kernel_main.
    // نرسل MSG_REGISTER كما يتوقعه init/src/main.rs.
    //
    // ⚠️  حقل port في جسم رسالة MSG_REGISTER (raw[18]):
    // القيمة المحطوطة هنا (0) هي فهرس بمصفوفة منافذ vfs_server نفسه —
    // وليست قناة عامة يمكن لأي طرف ثالث الوصول إليها مباشرة.
    // في Phase 2 (init فقط يكلم VFS)، هذا الرقم لا قيمة عملية له
    // لأن init أصلاً يعرف vfs_server عبر الربط المباشر من kernel_main.
    // سيُستبدل بآلية Capability حقيقية في Phase 3+.
    // ═══════════════════════════════════════════════════════════════════
    {
        let mut reg_msg = [0u8; MSG_SIZE];
        reg_msg[0] = MSG_REGISTER;
        // الاسم في [2..18] — 16 بايت مُحشوة بـ \0
        let name = b"vfs_server\0\0\0\0\0\0";
        reg_msg[2..18].copy_from_slice(name);
        // port في [18] — قيمة محلية بلا معنى عالمي (انظر التعليق أعلاه)
        reg_msg[18] = 0;

        sys::send(0, &reg_msg); // ports[0] → init
        sys::print("[vfs] registered with init\n");
    }

    // ═══════════════════════════════════════════════════════════════════
    // خطوة 2: Self-test داخلي (لا IPC — استدعاء مباشر لـ ramfs/handles)
    //
    // لا يتطلب roundtrip IPC لأن vfs_server يختبر طبقاته الداخلية فقط.
    // ═══════════════════════════════════════════════════════════════════
    {
        let hostname_file = ramfs::lookup_file(b"/etc/hostname");
        match hostname_file {
            None => {
                sys::print("[vfs] FATAL: self-test FAIL — /etc/hostname not found\n");
                sys::exit();
            }
            Some(file) => {
                let handle_id = handles::open(file);
                match handle_id {
                    None => {
                        sys::print("[vfs] FATAL: self-test FAIL — handle table full\n");
                        sys::exit();
                    }
                    Some(hid) => {
                        let mut buf = [0u8; 16];
                        let n = handles::read(hid, 0, &mut buf);
                        handles::close(hid);

                        if n > 0 && &buf[..n as usize] == b"dijlah\n" {
                            sys::print("[vfs] self-test OK: /etc/hostname -> dijlah\n");
                        } else {
                            sys::print("[vfs] WARN: self-test /etc/hostname data mismatch\n");
                        }
                    }
                }
            }
        }
    }

    // ═══════════════════════════════════════════════════════════════════
    // خطوة 3: حلقة استقبال الطلبات
    //
    // المرسل الوحيد في Phase 3: init (عبر ports[N] → vfs_server).
    // الردّ عبر find_port_for_pid(sender_pid) — مو عبر ports[0] أعمى.
    //
    // ⚠️  raw[1] (reply_port) يُقرأ لكن لا يُستخدم — محجوز للمستقبل.
    // ═══════════════════════════════════════════════════════════════════
    let mut buf = [0u8; MSG_SIZE];
    let mut first_request = true;
    loop {
        let received = sys::recv(&mut buf);
        if received == 0 || received == u64::MAX {
            sys::yield_now();
            continue;
        }

        // 🆕 اعرف PID المرسل الفعلي عبر SYS_GET_SENDER
        let sender_pid = sys::get_sender();

        // طباعة PID أول طلب حقيقي — تحقق من صحة SYS_GET_SENDER
        if first_request {
            first_request = false;
            sys::print("[vfs] first request from PID: ");
            let mut pid_buf = [0u8; 20];
            let s = sys::u64_to_str(sender_pid, &mut pid_buf);
            sys::write(s);
            sys::print("\n");
            // المتوقع: "[vfs] first request from PID: 1"
        }

        let req = VfsMsg { raw: buf };
        let reply = match req.kind() {

            VFS_OPEN => {
                let path = req.path();
                match ramfs::lookup_file(path) {
                    None => VfsMsg::reply_err(VFS_ERR_NOTFOUND),
                    Some(file) => {
                        match handles::open(file) {
                            None     => VfsMsg::reply_err(VFS_ERR_FULL),
                            Some(id) => VfsMsg::reply_open(id),
                        }
                    }
                }
            }

            VFS_READ => {
                let id     = req.handle();
                let offset = req.offset();
                let len    = req.read_len() as usize;
                let mut data = [0u8; 116];
                let capped = len.min(116);
                let n = handles::read(id, offset, &mut data[..capped]);
                if n == 0 && len > 0 {
                    VfsMsg::reply_err(VFS_ERR_NOTFOUND)
                } else {
                    VfsMsg::reply_read(&data[..n as usize])
                }
            }

            VFS_STAT => {
                let path = req.path();
                match ramfs::stat(path) {
                    None              => VfsMsg::reply_err(VFS_ERR_NOTFOUND),
                    Some((sz, isdir)) => VfsMsg::reply_stat(sz, isdir),
                }
            }

            VFS_LIST => {
                let path = req.path();
                let mut out = [0u8; 116];
                let n = ramfs::list_dir(path, &mut out);
                if n == 0 {
                    VfsMsg::reply_err(VFS_ERR_NOTFOUND)
                } else {
                    VfsMsg::reply_list(&out[..n])
                }
            }

            VFS_CLOSE => {
                handles::close(req.handle());
                VfsMsg { raw: { let mut m = [0u8; MSG_SIZE]; m[0] = VFS_ACK; m } }
            }

            _ => VfsMsg::reply_err(VFS_ERR_PERM),
        };

        // الردّ: ابحث عن منفذ نحو sender_pid
        // الفشل: تجاهل الرسالة + تحذير مرئي (لا إرسال لجهة خاطئة)
        match find_port_for_pid(sender_pid) {
            Some(port) => { sys::send(port, &reply.raw); }
            None => {
                sys::print("[vfs] WARN: unknown sender PID — reply dropped\n");
            }
        }
    }
}

/// خريطة PID → port_index للردّ
///
/// Phase 3: init (PID 1) دائماً على ports[0] (مضمون بـ kernel_grant_port_pair)
/// Phase 4+: ستُستبدل بـ service discovery عام عبر init Registry
fn find_port_for_pid(pid: u64) -> Option<usize> {
    if pid == 1 { Some(0) } else { None }
}

#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    sys::print("[vfs] PANIC — system halted\n");
    sys::exit()
}
