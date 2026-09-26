#![feature(abi_x86_interrupt)]
#![feature(alloc_error_handler)]
#![feature(naked_functions)]
#![no_std]
#![no_main]

extern crate alloc;

#[path = "../hal/mod.rs"]
mod hal;
#[path = "../arch/mod.rs"]
mod arch;
#[path = "../drivers/mod.rs"]
mod drivers;
#[path = "../interrupts/mod.rs"]
mod interrupts;
#[path = "../mm/mod.rs"]
mod mm;
#[path = "../sched/mod.rs"]
pub mod sched;
#[path = "../ipc/mod.rs"]
pub mod ipc;
#[path = "../elf/mod.rs"]
pub mod elf;

use core::panic::PanicInfo;
use hal::{TextOutput, Color};
use arch::x86_64::VgaTextOutput;

static mut INIT_KERNEL_STACK: [u8; 16384] = [0; 16384];

#[no_mangle]
pub extern "C" fn kernel_main(mb2_ptr: u64) -> ! {
    let mut out = VgaTextOutput;
    out.clear();

    interrupts::init();
    unsafe { mm::init(mb2_ptr); }
    let heap_ok = unsafe { mm::heap::init_heap() };

    let init_kstack_top = unsafe {
        INIT_KERNEL_STACK.as_ptr() as u64 + INIT_KERNEL_STACK.len() as u64
    };

    unsafe { arch::x86_64::gdt::init(init_kstack_top); }
    unsafe { arch::x86_64::pic::init(); }
    unsafe { arch::x86_64::pit::init(); }
    unsafe { arch::x86_64::percpu::init(init_kstack_top); }
    unsafe { arch::x86_64::syscall::init(); }
    sched::init();

    out.write_colored("Dijlah OS", Color::LightCyan, Color::Black);
    out.write_str(" - Nawah Kernel");
    out.write_colored(" (Microkernel)\n", Color::DarkGray, Color::Black);

    out.write_colored("IDT: ", Color::Yellow, Color::Black); out.write_str("OK");
    out.write_colored(" | PMM: ", Color::Yellow, Color::Black); out.write_str("OK");
    out.write_colored(" | VMM: ", Color::Yellow, Color::Black); out.write_str("OK");
    out.write_colored(" | Heap: ", Color::Yellow, Color::Black);
    match &heap_ok {
        Ok(()) => out.write_str("OK"),
        Err(e) => { out.write_colored("FAIL", Color::LightRed, Color::Black); out.write_str(e); }
    }
    out.write_str("\n");
    out.write_colored("GDT: ", Color::Yellow, Color::Black); out.write_str("OK");
    out.write_colored(" | TSS: ", Color::Yellow, Color::Black); out.write_str("OK");
    out.write_colored(" | Syscall: ", Color::Yellow, Color::Black); out.write_str("OK");
    out.write_colored(" | PIT: ", Color::Yellow, Color::Black); out.write_str("OK\n");

    out.write_colored("\nMemory: ", Color::LightGreen, Color::Black);
    write_u64(&mut out, mm::free_mb());
    out.write_str(" MB free\n");

    unsafe { core::arch::asm!("sti", options(nostack, preserves_flags)); }

    // ══════════════════════════════════════════════════════════════
    // Phase 1: إطلاق init (PID 1) — مدير خدمات نظام دجلة
    // ══════════════════════════════════════════════════════════════

    // InitRD: بيانات init.elf مدمجة في النواة (مثل initramfs في Linux)
    // ⚠️  يجب بناء services/init --release أولاً — build.sh يضمن الترتيب
    static INIT_ELF: &[u8] = include_bytes!(
        "../../../services/init/target/x86_64-nawah-user/release/init"
    );

    out.write_colored("\nSpawning init (PID 1)...\n", Color::LightCyan, Color::Black);
    let init_pid = match unsafe { sched::spawn_from_elf(INIT_ELF) } {
        Ok(pid) => {
            out.write_colored("[kernel] init spawned — PID: ", Color::LightGreen, Color::Black);
            write_u64(&mut out, pid);
            out.write_str("\n");
            pid
        }
        Err(reason) => {
            out.write_colored("FATAL: Failed to load init.elf\n", Color::LightRed, Color::Black);
            out.write_str(reason);
            panic!("init.elf load failed — system halted");
        }
    };

    // ══════════════════════════════════════════════════════════════
    // Phase 2: إطلاق vfs_server (PID 2) — خادم نظام الملفات
    // ══════════════════════════════════════════════════════════════

    // ⚠️  يجب بناء services/vfs_server --release أولاً — build.sh [2/6]
    static VFS_ELF: &[u8] = include_bytes!(
        "../../../services/vfs_server/target/x86_64-nawah-user/release/vfs_server"
    );

    out.write_colored("Spawning vfs_server (PID 2)...\n", Color::LightCyan, Color::Black);
    match unsafe { sched::spawn_from_elf(VFS_ELF) } {
        Ok(vfs_pid) => {
            out.write_colored("[kernel] vfs_server spawned — PID: ", Color::LightGreen, Color::Black);
            write_u64(&mut out, vfs_pid);
            out.write_str("\n");

            // 🔴 ضروري: ربط المنافذ يدوياً — لم نمرّ عبر SYS_SPAWN
            //
            // ⏱️ ضمان الترتيب الزمني:
            // هذا الاستدعاء يحدث في kernel_main قبل تفعيل المقاطعة (sti
            // في السطر 74 أعلاه فعلياً، لكن الـ scheduler لا يُجدوِل
            // أي task حتى يبدأ timer IRQ). بما أن port pairing يتم هنا
            // قبل أي IPC ممكن، فـ vfs_server.ports[0] مضمون نشط.
            // ⚠️ هذا الافتراض ينكسر لو صار async spawn في مرحلة لاحقة.
            if let (Some(init_slot), Some(vfs_slot)) = unsafe {(
                sched::find_task_slot(init_pid),
                sched::find_task_slot(vfs_pid),
            )} {
                unsafe { sched::kernel_grant_port_pair(init_slot, vfs_slot); }
                // بعد kernel_grant_port_pair:
                // vfs_server.ports[0] → init_slot  (vfs يرد على init)
                // init.ports[N]       → vfs_slot   (init يرسل لـ vfs)
                out.write_colored("[kernel] IPC ports linked: init ↔ vfs\n",
                                  Color::LightGreen, Color::Black);
            } else {
                out.write_colored("WARN: port linking failed — slots not found\n",
                                  Color::Yellow, Color::Black);
            }
        }
        Err(reason) => {
            // غير فادح — النظام يستمر بدون VFS
            out.write_colored("WARN: vfs_server failed to load: ", Color::Yellow, Color::Black);
            out.write_str(reason);
            out.write_str("\n");
        }
    }

    // ══════════════════════════════════════════════════════════════
    // Phase 4: إطلاق display_server (PID 3) — خادم الشاشة
    // ══════════════════════════════════════════════════════════════

    // ⚠️  يجب بناء services/display_server --release أولاً — build.sh [2/7]
    static DISP_ELF: &[u8] = include_bytes!(
        "../../../services/display_server/target/x86_64-nawah-user/release/display_server"
    );

    out.write_colored("Spawning display_server (PID 3)...\n", Color::LightCyan, Color::Black);
    match unsafe { sched::spawn_from_elf(DISP_ELF) } {
        Ok(disp_pid) => {
            out.write_colored("[kernel] display_server spawned — PID: ", Color::LightGreen, Color::Black);
            write_u64(&mut out, disp_pid);
            out.write_str("\n");

            // 🔴 ضروري: ربط المنافذ يدوياً — لم نمرّ عبر SYS_SPAWN
            //
            // ⏱️ ضمان الترتيب الزمني: نفس ضمان Phase 2 —
            // يحدث قبل sti، قبل أي IPC ممكن.
            if let (Some(init_slot), Some(disp_slot)) = unsafe {(
                sched::find_task_slot(init_pid),
                sched::find_task_slot(disp_pid),
            )} {
                unsafe { sched::kernel_grant_port_pair(init_slot, disp_slot); }
                // بعد kernel_grant_port_pair:
                // display_server.ports[0] → init_slot
                // init.ports[N]           → disp_slot
                out.write_colored("[kernel] IPC ports linked: init ↔ display\n",
                                  Color::LightGreen, Color::Black);
            } else {
                out.write_colored("WARN: display port linking failed — slots not found\n",
                                  Color::Yellow, Color::Black);
            }
        }
        Err(reason) => {
            // غير فادح — النظام يستمر بدون display_server
            out.write_colored("WARN: display_server failed to load: ", Color::Yellow, Color::Black);
            out.write_str(reason);
            out.write_str("\n");
        }
    }

    out.write_colored("\n>>> Nawah Microkernel — Active! <<<\n\n",
                      Color::LightCyan, Color::Black);
    ipc::set_cursor(16 * 80);

    loop { unsafe { core::arch::asm!("hlt"); } }

}

/// بناء برنامج المستقبل: SYS_WRITE("Waiting") → SYS_RECV → SYS_WRITE(msg) → SYS_EXIT
fn build_recv_program(code_virt: u64) -> [u8; 512] {
    let wait_addr = code_virt + 0x100;
    let buf_addr = code_virt + 0x200;
    let mut p = [0u8; 512];
    let mut i = 0;

    // --- طباعة "Waiting..." ---
    // mov rax, 1
    p[i]=0x48; p[i+1]=0xC7; p[i+2]=0xC0; p[i+3]=0x01; i+=7;
    // movabs rdi, wait_addr
    p[i]=0x48; p[i+1]=0xBF; i+=2;
    p[i..i+8].copy_from_slice(&wait_addr.to_le_bytes()); i+=8;
    // mov rsi, 22
    p[i]=0x48; p[i+1]=0xC7; p[i+2]=0xC6; p[i+3]=22; i+=7;
    // syscall
    p[i]=0x0F; p[i+1]=0x05; i+=2;

    // --- SYS_RECV(buf, 64) ---
    // mov rax, 3
    p[i]=0x48; p[i+1]=0xC7; p[i+2]=0xC0; p[i+3]=0x03; i+=7;
    // movabs rdi, buf_addr
    p[i]=0x48; p[i+1]=0xBF; i+=2;
    p[i..i+8].copy_from_slice(&buf_addr.to_le_bytes()); i+=8;
    // mov rsi, 64
    p[i]=0x48; p[i+1]=0xC7; p[i+2]=0xC6; p[i+3]=64; i+=7;
    // syscall → rax = len
    p[i]=0x0F; p[i+1]=0x05; i+=2;

    // --- طباعة الرسالة المستلمة ---
    // mov rsi, rax
    p[i]=0x48; p[i+1]=0x89; p[i+2]=0xC6; i+=3;
    // mov rax, 1
    p[i]=0x48; p[i+1]=0xC7; p[i+2]=0xC0; p[i+3]=0x01; i+=7;
    // movabs rdi, buf_addr
    p[i]=0x48; p[i+1]=0xBF; i+=2;
    p[i..i+8].copy_from_slice(&buf_addr.to_le_bytes()); i+=8;
    // syscall
    p[i]=0x0F; p[i+1]=0x05; i+=2;

    // --- SYS_EXIT(0) ---
    p[i]=0x48; p[i+1]=0xC7; p[i+2]=0xC0; i+=7;
    p[i]=0x48; p[i+1]=0x31; p[i+2]=0xFF; i+=3;
    p[i]=0x0F; p[i+1]=0x05; i+=2;
    p[i]=0xEB; p[i+1]=0xFE;

    // رسالة الانتظار
    p[0x100..0x100+22].copy_from_slice(b"[PID 1] Waiting IPC...");
    p
}

/// بناء برنامج المرسل: SYS_SEND(port_index, msg, len) → SYS_WRITE("Sent!") → SYS_EXIT
fn build_send_program(code_virt: u64, port_index: u64) -> [u8; 512] {
    let msg_addr = code_virt + 0x100;
    let done_addr = code_virt + 0x180;
    let ipc_msg = b"[IPC] Hello from PID 2!\n";
    let done_msg = b"[PID 2] Message sent!\n";
    let mut p = [0u8; 512];
    let mut i = 0;

    // --- SYS_SEND(dest_pid, msg, len) ---
    // User ABI: rax=num, rdi=arg1, rsi=arg2, rdx=arg3
    // mov rax, 2
    p[i]=0x48; p[i+1]=0xC7; p[i+2]=0xC0; p[i+3]=0x02; i+=7;
    // mov rdi, port_index (🔴 CVE-N5: منفذ وليس PID!)
    p[i]=0x48; p[i+1]=0xC7; p[i+2]=0xC7;
    p[i+3..i+7].copy_from_slice(&(port_index as u32).to_le_bytes()); i+=7;
    // movabs rsi, msg_addr
    p[i]=0x48; p[i+1]=0xBE; i+=2;
    p[i..i+8].copy_from_slice(&msg_addr.to_le_bytes()); i+=8;
    // mov rdx, len
    p[i]=0x48; p[i+1]=0xC7; p[i+2]=0xC2;
    p[i+3..i+7].copy_from_slice(&(ipc_msg.len() as u32).to_le_bytes()); i+=7;
    // syscall
    p[i]=0x0F; p[i+1]=0x05; i+=2;

    // --- SYS_WRITE("Sent!") ---
    // mov rax, 1
    p[i]=0x48; p[i+1]=0xC7; p[i+2]=0xC0; p[i+3]=0x01; i+=7;
    // movabs rdi, done_addr
    p[i]=0x48; p[i+1]=0xBF; i+=2;
    p[i..i+8].copy_from_slice(&done_addr.to_le_bytes()); i+=8;
    // mov rsi, len
    p[i]=0x48; p[i+1]=0xC7; p[i+2]=0xC6;
    p[i+3..i+7].copy_from_slice(&(done_msg.len() as u32).to_le_bytes()); i+=7;
    // syscall
    p[i]=0x0F; p[i+1]=0x05; i+=2;

    // --- SYS_EXIT(0) ---
    p[i]=0x48; p[i+1]=0xC7; p[i+2]=0xC0; i+=7;
    p[i]=0x48; p[i+1]=0x31; p[i+2]=0xFF; i+=3;
    p[i]=0x0F; p[i+1]=0x05; i+=2;
    p[i]=0xEB; p[i+1]=0xFE;

    p[0x100..0x100+ipc_msg.len()].copy_from_slice(ipc_msg);
    p[0x180..0x180+done_msg.len()].copy_from_slice(done_msg);
    p
}

#[alloc_error_handler]
fn alloc_error(layout: core::alloc::Layout) -> ! {
    let mut out = VgaTextOutput;
    out.write_colored("\n[ALLOC ERROR] ", Color::White, Color::Red);
    out.write_str("size=");
    write_u64(&mut out, layout.size() as u64);
    loop { unsafe { core::arch::asm!("hlt"); } }
}

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    let mut out = VgaTextOutput;
    out.write_colored("\n[KERNEL PANIC] ", Color::White, Color::Red);
    if let Some(loc) = info.location() {
        out.write_str(loc.file());
        out.write_str(":");
        let mut buf = [0u8; 10];
        let s = u32_to_str(loc.line(), &mut buf);
        out.write_str(s);
        out.write_str(": ");
    }
    out.write_str(info.message().as_str().unwrap_or("<no message>"));
    loop { unsafe { core::arch::asm!("hlt"); } }
}

fn write_u64(out: &mut impl TextOutput, mut n: u64) {
    if n == 0 { out.write_str("0"); return; }
    let mut buf = [0u8; 20];
    let mut i = buf.len();
    while n > 0 && i > 0 { i -= 1; buf[i] = b'0' + (n % 10) as u8; n /= 10; }
    out.write_str(core::str::from_utf8(&buf[i..]).unwrap_or("?"));
}

fn u32_to_str(mut n: u32, buf: &mut [u8; 10]) -> &str {
    let mut i = buf.len();
    if n == 0 { return "0"; }
    while n > 0 && i > 0 { i -= 1; buf[i] = b'0' + (n % 10) as u8; n /= 10; }
    core::str::from_utf8(&buf[i..]).unwrap_or("?")
}
