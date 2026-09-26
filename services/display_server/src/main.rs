//! display_server — خادم الشاشة في Dijlah OS (PID 3)
//!
//! المسؤوليات:
//! - كتابة النصوص على VGA بمواضع وألوان محددة عبر SYS_DRAW
//! - استقبال طلبات DISP_PRINT / DISP_CLEAR من init والخدمات الأخرى
//! - الردّ بـ DISP_ACK/NAK عبر IPC
//!
//! تسلسل الإقلاع:
//! 1. التسجيل مع init (MSG_REGISTER "display")
//! 2. مسح الشاشة + رسالة ترحيب
//! 3. حلقة IPC

#![no_std]
#![no_main]

mod protocol;
mod vga;

use nawah_api as sys;
use protocol::*;

/// نقطة الدخول — يُستدعى من nawah_api/_start بعد تهيئة المكدس
#[no_mangle]
pub extern "C" fn _start() -> ! {
    // ═══════════════════════════════════════════════════════════════════
    // خطوة 1: التسجيل مع init — نفس نمط vfs_server
    //
    // init يحتفظ بخريطة name→slot للخدمات — هذا يضيف "display" فيها.
    // الردّ (MSG_ACK) يُتجاهل في Phase 4 — لا نحتاجه للتشغيل.
    // ═══════════════════════════════════════════════════════════════════
    {
        let mut reg = [0u8; MSG_SIZE];
        reg[0] = MSG_REGISTER;                         // kind = 0x01
        // raw[1]: data_len — غير مستخدم (محجوز لاحقاً)
        // raw[2..18]: name (16 بايت، null-padded)
        let name = b"display\0\0\0\0\0\0\0\0\0";
        reg[2..18].copy_from_slice(name);
        // raw[18..26]: port — رقم المنفذ المحلي (Phase 5: service discovery)
        sys::send(0, &reg); // ports[0] → init — مضمون بـ kernel_grant_port_pair
    }

    // ═══════════════════════════════════════════════════════════════════
    // خطوة 2: مسح الشاشة + رسالة ترحيب مرئية
    //
    // هذا أول ظهور بصري لـ display_server — يُثبت أن SYS_DRAW يعمل
    // قبل استقبال أي طلب IPC.
    // ═══════════════════════════════════════════════════════════════════
    vga::clear(COLOR_BLACK);
    vga::print_at(0, 0, b"Dijlah OS - display_server active", COLOR_LGREEN, COLOR_BLACK);
    sys::print("[disp] display_server active\n");

    // ═══════════════════════════════════════════════════════════════════
    // خطوة 3: حلقة استقبال الطلبات
    //
    // المرسل الوحيد في Phase 4: init (عبر ports[N] → display_server).
    // الردّ عبر find_port_for_pid(sender_pid).
    //
    // ⚠️  DISP_SCROLL غير مُنفَّذ هنا — Phase 5 مع shell.
    // ═══════════════════════════════════════════════════════════════════
    let mut buf = [0u8; MSG_SIZE];
    loop {
        let received = sys::recv(&mut buf);
        if received == 0 || received == u64::MAX {
            sys::yield_now();
            continue;
        }

        // اعرف PID المرسل الفعلي عبر SYS_GET_SENDER
        let sender_pid = sys::get_sender();

        let req   = DisplayMsg { raw: buf };
        let reply = match req.kind() {

            DISP_PRINT => {
                // تحقق من حدود col/row قبل الرسم
                if req.col() >= 80 || req.row() >= 25 {
                    DisplayMsg::reply_nak()
                } else {
                    vga::print_at(req.col(), req.row(), req.text(), req.fg(), req.bg());
                    DisplayMsg::reply_ack()
                }
            }

            DISP_CLEAR => {
                vga::clear(req.bg());
                DisplayMsg::reply_ack()
            }

            // DISP_SCROLL — Phase 5
            DISP_SCROLL => { DisplayMsg::reply_nak() }

            _ => { DisplayMsg::reply_nak() }
        };

        // الردّ: ابحث عن منفذ نحو sender_pid
        // الفشل: تجاهل الرسالة + تحذير مرئي (لا إرسال لجهة خاطئة)
        match find_port_for_pid(sender_pid) {
            Some(port) => { sys::send(port, &reply.raw); }
            None => {
                sys::print("[disp] WARN: unknown sender PID — reply dropped\n");
            }
        }
    }
}

/// خريطة PID → port_index للردّ
///
/// Phase 4: init (PID 1) دائماً على ports[0] (مضمون بـ kernel_grant_port_pair)
/// Phase 5+: ستُستبدل بـ service discovery عبر init Registry
fn find_port_for_pid(pid: u64) -> Option<usize> {
    if pid == 1 { Some(0) } else { None }
}

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    sys::print("[disp] PANIC\n");
    loop { sys::yield_now(); }
}
