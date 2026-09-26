#![no_std]
#![no_main]

mod protocol;
mod registry;

use nawah_api as sys;
use protocol::{ServiceMsg, MSG_REGISTER, MSG_LOOKUP, MSG_ACK, MSG_NAK, MSG_SIZE};
use registry::ServiceRegistry;

#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
    sys::print("[init] Dijlah OS — Service Manager (PID 1) Active\n");

    let mut registry = ServiceRegistry::new();

    sys::print("[init] Service registry initialized (0/16)\n");

    // ═══════════════════════════════════════════════════════════════════
    // اختبار وظيفي داخلي (Phase 1 Smoke Test)
    //
    // ⚠️  دين تقني معروف ومتعمد:
    // بعد هذا الاختبار، registry.count == 1 (لا 0) للأبد.
    // "test_svc" ستبقى مُسجّلة بـ port=1 طول عمر النظام.
    // هذا قرار مقصود لـ Phase 1 — الخدمات الحقيقية تبدأ من slot[1].
    // لا تحذف هذا الـ entry في Phase 2+ بدون تحديث اختبار التحقق أولاً.
    //
    // لماذا self-test وليس roundtrip IPC؟
    // SYS_RECV (ipc/mod.rs:150) يُعيد msg.len فقط — sender_pid موجود
    // داخل IpcMessage (ipc/mod.rs:27) لكنه لا يُعاد لـ Ring 3 حالياً.
    // الـ roundtrip الحقيقي يحتاج تعديل SYS_RECV في Phase 2.
    // ═══════════════════════════════════════════════════════════════════
    {
        let test_name = b"test_svc\0\0\0\0\0\0\0\0"; // 16 بايت ثابتة
        if registry.register(test_name, 1) {
            sys::print("[init] self-test OK: registered test_svc\n");
        } else {
            sys::print("[init] self-test FAIL: registry.register returned false\n");
        }

        // lookup يبحث بالاسم المقصوص عند \0 — مطابقة كاملة (registry.rs)
        if registry.lookup(b"test_svc").is_some() {
            sys::print("[init] self-test OK: lookup test_svc found\n");
        } else {
            sys::print("[init] self-test FAIL: lookup returned None\n");
        }
    }

    // حلقة معالجة رسائل الخدمات الرئيسية
    let mut buf = [0u8; MSG_SIZE];
    loop {
        let received = sys::recv(&mut buf); // nawah_api:156 — يحظر حتى وصول رسالة
        if received == 0 || received == u64::MAX {
            sys::yield_now(); // nawah_api:161
            continue;
        }

        let msg = ServiceMsg { raw: buf };
        match msg.kind() {
            MSG_REGISTER => {
                let name = msg.name_trimmed(); // &[u8] مقصوص عند \0، بدون مربعات ■
                let port = msg.extra()[0] as usize;

                if registry.register(name, port) {
                    sys::print("[init] registered: ");
                    sys::write(name); // nawah_api:141 — يقبل &[u8] مباشرة ✅
                    sys::print("\n");
                    // TODO Phase 2: sys::send(reply_port, &[MSG_ACK])
                    // سبب التأجيل: SYS_RECV (ipc/mod.rs:150) لا يُعيد sender_pid
                    // لفضاء المستخدم. sender_pid موجود في IpcMessage (ipc/mod.rs:27)
                    // لكن يحتاج تعديل SYS_RECV في Phase 2.
                    let _ = MSG_ACK;
                } else {
                    let _ = MSG_NAK;
                }
            }

            MSG_LOOKUP => {
                let _port = registry.lookup(msg.name_trimmed());
                // TODO Phase 2: رد بالمنفذ بعد إضافة sender_pid
            }

            _ => {} // رسائل غير معروفة تُتجاهل صمتاً
        }
    }
}

#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    sys::print("[init] PANIC — system halted\n");
    sys::exit() // nawah_api:134
}
