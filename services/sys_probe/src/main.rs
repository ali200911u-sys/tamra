// SPDX-License-Identifier: LicenseRef-Custom
// Copyright (c) 2026 Qtoom & Ameen. All rights reserved.

//! # sys_probe — اختبار حي لوحدة `tamra_ipc` ومدير الخدمات `init` وخادم العرض `display`

#![no_std]
#![no_main]

use display_fb::Rect;
use display_gfx::Canvas;
use libtamra::boot::exit;
use libtamra::ipc::{Endpoint, cap_mint};
use libtamra::mem::ShmRegion;
use libtamra::rt::ServiceCtx;
use libtamra::waitset::Waitset;
use libtamra::{service_entry, tprintln};
use qet4_abi::errno;
use qet4_abi::layout::PAGE_SIZE;
use qet4_abi::syscall::{CAP_READ, CAP_WRITE, EVT_READABLE, UserWaitEvent};
use tamra_ipc::codec::pack_pod;
use tamra_ipc::{DsdClient, DynamicClient, RegistryClient, ServerEvent, ServiceServer};
use tamra_proto::display::{
    DISPLAY_OP_CREATE_SURFACE, DISPLAY_OP_DESTROY_SURFACE, DISPLAY_OP_SET_PROPS,
    DisplayInfoMsg, SURFACE_FLAG_DECORATED, SURFACE_FLAG_RAISE, SURFACE_FLAG_VISIBLE,
    SurfacePropsMsg, SurfaceRectMsg,
};
use tamra_proto::dsd::{
    DSD_FLAG_RETAINED, DSD_OVERFLOW_DROP_OLDEST, DSD_SUB_RETAINED,
};
use tamra_proto::input::{
    INPUT_OP_POLL_EVENT, INPUT_OP_SUBSCRIBE, InputEventMsg, PointerBoundsMsg,
};
use tamra_proto::vfs::{
    VFS_ERR_EROFS, VFS_O_CREATE, VFS_O_READ, VFS_O_WRITE, VFS_OP_CLOSE, VFS_OP_OPEN,
    VFS_OP_READ, VFS_OP_READDIR, VFS_OP_UNLINK, VFS_OP_WRITE, VfsDirentMsg, VfsFdMsg,
    VfsPathMsg,
};
use tamra_proto::{
    BADGE_CLIENT_PREFIX, MsgHeader, ServiceKind, ServiceState, TELEMETRY_FLAG_AWAKE,
};

const PROBE_OP_ECHO: u16 = 0x7001;

fn verify_display_service(reg: &RegistryClient) {
    let mcount = reg.managed_count().unwrap_or_else(|e| {
        tprintln!("[sys_probe] ERR: managed_count failed ({})", e);
        exit(18);
    });
    if mcount < 2 {
        tprintln!("[sys_probe] ERR: expected >=2 managed services, got {}", mcount);
        exit(19);
    }
    for i in 0..mcount {
        let st = reg.managed_get(i).unwrap_or_else(|e| {
            tprintln!("[sys_probe] ERR: managed_get({}) failed ({})", i, e);
            exit(19);
        });
        let name = core::str::from_utf8(st.name_bytes()).unwrap_or("?");
        tprintln!(
            "[sys_probe] managed[{}]='{}' state={} mode={} pid={}",
            i,
            name,
            st.state,
            st.activation_mode,
            st.pid
        );
    }

    let disp = reg.wait_connect(b"display", 3000).unwrap_or_else(|e| {
        tprintln!("[sys_probe] ERR: wait_connect('display') failed ({})", e);
        exit(20);
    });

    let info_req = DisplayInfoMsg::empty(0);
    let (info, _) = disp
        .call_pod::<DisplayInfoMsg, DisplayInfoMsg>(&info_req, &[])
        .unwrap_or_else(|e| {
            tprintln!("[sys_probe] ERR: DISPLAY_OP_GET_INFO failed ({})", e);
            exit(21);
        });
    if info.width == 0 || info.height == 0 {
        tprintln!("[sys_probe] ERR: invalid DisplayInfo {}x{}", info.width, info.height);
        exit(22);
    }
    tprintln!(
        "[sys_probe] display info: {}x{} pitch={} fmt=0x{:x}",
        info.width,
        info.height,
        info.pitch,
        info.format
    );

    let tel0 = disp.inspect().unwrap_or_else(|e| {
        tprintln!("[sys_probe] ERR: display inspect0 failed ({})", e);
        exit(22);
    });
    if (tel0.power_flags & TELEMETRY_FLAG_AWAKE) == 0 || tel0.active_objects != 0 {
        tprintln!(
            "[sys_probe] ERR: unexpected telemetry0 flags=0x{:x} objs={}",
            tel0.power_flags,
            tel0.active_objects
        );
        exit(22);
    }
    match disp.sleep() {
        Err(code) if code == errno::EACCES => {
            tprintln!("[sys_probe] Display SLEEP ACL OK: unprivileged sleep rejected (EACCES=-13)");
        }
        other => {
            tprintln!("[sys_probe] ERR: expected EACCES on disp.sleep(), got {:?}", other.map(|_| ()));
            exit(22);
        }
    }

    // 1) إنشاء سطح رئيسي وربطه بذاكرة مشتركة Zero-Copy + رسم محتوى عبر display_gfx
    let win_w: u32 = 340;
    let win_h: u32 = 160;
    let pages = ((win_w as usize * win_h as usize * 4) + PAGE_SIZE as usize - 1) / PAGE_SIZE as usize;
    let mut shm1 = ShmRegion::create(pages).unwrap_or_else(|e| {
        tprintln!("[sys_probe] ERR: ShmRegion::create failed ({})", e);
        exit(23);
    });
    let vaddr1 = shm1.map_all(true).unwrap_or_else(|e| {
        tprintln!("[sys_probe] ERR: ShmRegion::map_all failed ({})", e);
        exit(24);
    });
    // SAFETY: `vaddr1` maps `win_w * win_h` readable/writable u32 pixels in ShmRegion.
    let buf1 = unsafe { core::slice::from_raw_parts_mut(vaddr1 as *mut u32, (win_w * win_h) as usize) };
    if let Some(mut c) = Canvas::new(buf1, win_w, win_h, win_w as usize) {
        c.fill_gradient_v(Rect::new(0, 0, win_w, win_h), win_h, 0xFF_1E_29_3B, 0xFF_0F_17_2A);
        c.fill_rect(Rect::new(14, 16, win_w - 28, 30), 0xFF_03_69_A1);
        c.draw_str(24, 23, b"Tamra Display Client #1", 0xFF_FF_FF_FF, None);
        c.draw_str(24, 62, b"Zero-Copy SHM + WC VRAM", 0xFF_38_BD_F8, None);
        c.draw_str(24, 88, b"Isolated Ring 3 Service", 0xFF_FB_BF_24, None);
    }

    let shm1_ro = cap_mint(shm1.cap_slot(), 0, CAP_READ, 0).unwrap_or_else(|e| {
        tprintln!("[sys_probe] ERR: mint shm1_ro failed ({})", e);
        exit(25);
    });
    let live1 = Endpoint::create().unwrap_or_else(|_| exit(26));
    let live1_ro = live1.mint_self(CAP_READ, 0).unwrap_or_else(|_| exit(27));
    let live1_ro_raw = live1_ro.into_raw();

    let create_req = SurfacePropsMsg::new(
        DISPLAY_OP_CREATE_SURFACE,
        0,
        80,
        70,
        win_w,
        win_h,
        SURFACE_FLAG_VISIBLE | SURFACE_FLAG_DECORATED,
    );
    let (s1_rep, _) = disp
        .call_pod::<SurfacePropsMsg, SurfacePropsMsg>(&create_req, &[shm1_ro, live1_ro_raw])
        .unwrap_or_else(|e| {
            tprintln!("[sys_probe] ERR: CREATE_SURFACE #1 failed ({})", e);
            exit(28);
        });
    let surf1_id = s1_rep.surface_id;
    let tel1 = disp.inspect().unwrap_or_else(|_| exit(28));
    if tel1.active_objects != 1 {
        tprintln!("[sys_probe] ERR: expected inspect active_objects=1, got {}", tel1.active_objects);
        exit(28);
    }
    tprintln!(
        "[sys_probe] Display Inspect OK (active_objects={} ops={} presents={})",
        tel1.active_objects,
        tel1.ops_count,
        tel1.secondary_count
    );

    // تعديل محتوى السطح، تحريكه للأمام ثم تحديث مستطيل COMMIT_RECT
    if let Some(mut c) = Canvas::new(buf1, win_w, win_h, win_w as usize) {
        c.fill_rect(Rect::new(24, 118, 220, 22), 0xFF_16_A3_4A);
        c.draw_str(32, 121, b"CommitRect OK!", 0xFF_FF_FF_FF, None);
    }
    let move_req = SurfacePropsMsg::new(
        DISPLAY_OP_SET_PROPS,
        surf1_id,
        120,
        90,
        win_w,
        win_h,
        SURFACE_FLAG_VISIBLE | SURFACE_FLAG_DECORATED | SURFACE_FLAG_RAISE,
    );
    let _ = disp
        .call_pod::<SurfacePropsMsg, SurfacePropsMsg>(&move_req, &[])
        .unwrap_or_else(|_| exit(29));
    let commit_req = SurfaceRectMsg::commit(surf1_id, 24, 118, 220, 22);
    let _ = disp
        .call_pod::<SurfaceRectMsg, MsgHeader>(&commit_req, &[])
        .unwrap_or_else(|_| exit(30));

    // تدمير السطح الأول صراحةً وتحرير SHM الأول
    let destroy_req = SurfacePropsMsg::with_status(DISPLAY_OP_DESTROY_SURFACE, surf1_id, 0);
    let _ = disp
        .call_pod::<SurfacePropsMsg, SurfacePropsMsg>(&destroy_req, &[])
        .unwrap_or_else(|_| exit(31));
    drop(shm1);
    drop(live1);

    // 2) إنشاء سطح ثانٍ مع Liveness Endpoint ثم الخروج دون Destroy لاختبار التنظيف التلقائي عبر EVT_PEER_CLOSED!
    let mut shm2 = ShmRegion::create(4).unwrap_or_else(|_| exit(32));
    let _ = shm2.map_all(true).unwrap_or_else(|_| exit(33));
    let shm2_ro = cap_mint(shm2.cap_slot(), 0, CAP_READ, 0).unwrap_or_else(|_| exit(34));
    let live2 = Endpoint::create().unwrap_or_else(|_| exit(35));
    let live2_ro = live2.mint_self(CAP_READ, 0).unwrap_or_else(|_| exit(36));
    let create2 = SurfacePropsMsg::new(
        DISPLAY_OP_CREATE_SURFACE,
        0,
        480,
        140,
        48,
        48,
        SURFACE_FLAG_VISIBLE,
    );
    let (s2_rep, _) = disp
        .call_pod::<SurfacePropsMsg, SurfacePropsMsg>(&create2, &[shm2_ro, live2_ro.into_raw()])
        .unwrap_or_else(|_| exit(37));
    tprintln!(
        "[sys_probe] Display OK (surf#1 create+commit+move+destroy, surf#2={} peer-close test)",
        s2_rep.surface_id
    );
    // عدم استدعاء DESTROY على surf#2 عمداً؛ عند خروج sys_probe يتولى EVT_PEER_CLOSED حذفه من display!
}

fn verify_input_service(reg: &RegistryClient) {
    let inp = reg.wait_connect(b"input", 3000).unwrap_or_else(|e| {
        tprintln!("[sys_probe] ERR: wait_connect('input') failed ({})", e);
        exit(40);
    });

    let tel0 = inp.inspect().unwrap_or_else(|e| {
        tprintln!("[sys_probe] ERR: input inspect0 failed ({})", e);
        exit(41);
    });
    if (tel0.power_flags & TELEMETRY_FLAG_AWAKE) == 0 {
        tprintln!("[sys_probe] ERR: input not awake (flags=0x{:x})", tel0.power_flags);
        exit(41);
    }
    match inp.sleep() {
        Err(code) if code == errno::EACCES => {
            tprintln!("[sys_probe] Input SLEEP ACL OK: unprivileged sleep rejected (EACCES=-13)");
        }
        other => {
            tprintln!("[sys_probe] ERR: expected EACCES on inp.sleep(), got {:?}", other.map(|_| ()));
            exit(42);
        }
    }

    let bounds = PointerBoundsMsg::new(1024, 768);
    let _ = inp
        .call_pod::<PointerBoundsMsg, MsgHeader>(&bounds, &[])
        .unwrap_or_else(|e| {
            tprintln!("[sys_probe] ERR: INPUT_OP_SET_POINTER_BOUNDS failed ({})", e);
            exit(43);
        });

    let poll_req = MsgHeader::new(INPUT_OP_POLL_EVENT, 0);
    let _ = inp
        .call_pod::<MsgHeader, InputEventMsg>(&poll_req, &[])
        .unwrap_or_else(|e| {
            tprintln!("[sys_probe] ERR: INPUT_OP_POLL_EVENT failed ({})", e);
            exit(44);
        });

    let sub_ep = Endpoint::create().unwrap_or_else(|_| exit(45));
    let sub_wr = sub_ep.mint_self(CAP_WRITE, 0).unwrap_or_else(|_| exit(46));
    let live_ep = Endpoint::create().unwrap_or_else(|_| exit(47));
    let live_ro = live_ep.mint_self(CAP_READ, 0).unwrap_or_else(|_| exit(48));
    let sub_req = MsgHeader::new(INPUT_OP_SUBSCRIBE, 0);
    let _ = inp
        .call_pod::<MsgHeader, MsgHeader>(&sub_req, &[sub_wr.into_raw(), live_ro.into_raw()])
        .unwrap_or_else(|e| {
            tprintln!("[sys_probe] ERR: INPUT_OP_SUBSCRIBE failed ({})", e);
            exit(49);
        });
    let tel1 = inp.inspect().unwrap_or_else(|_| exit(50));
    if tel1.active_objects < 1 {
        tprintln!("[sys_probe] ERR: expected input subscriber >= 1, got {}", tel1.active_objects);
        exit(50);
    }
    tprintln!(
        "[sys_probe] Input OK (subs={} keys={} mice={} cursor=({},{}))",
        tel1.active_objects,
        tel1.ops_count,
        tel1.secondary_count,
        (tel1.metric_aux >> 16) as u16,
        (tel1.metric_aux & 0xFFFF) as u16
    );
}

fn verify_vfs_service(reg: &RegistryClient) {
    // 1) تأكد أن عملية لا تملك BOOT_FLAG_SHM_RO تُرفض من قراءة initrd SHM
    match reg.fetch_initrd_shm() {
        Err(code) if code == errno::EACCES => {
            tprintln!("[sys_probe] initrd SHM ACL OK: unauthorized fetch rejected (EACCES=-13)");
        }
        Ok(_) => {
            tprintln!("[sys_probe] ERR: expected EACCES on fetch_initrd_shm");
            exit(60);
        }
        Err(e) => {
            tprintln!("[sys_probe] ERR: unexpected fetch_initrd_shm err={}", e);
            exit(60);
        }
    }

    let vfs = reg.wait_connect(b"vfs", 3000).unwrap_or_else(|e| {
        tprintln!("[sys_probe] ERR: wait_connect('vfs') failed ({})", e);
        exit(61);
    });
    match vfs.sleep() {
        Err(code) if code == errno::EACCES => {
            tprintln!("[sys_probe] VFS SLEEP ACL OK: unprivileged sleep rejected (EACCES=-13)");
        }
        _ => {
            tprintln!("[sys_probe] ERR: expected EACCES on vfs.sleep()");
            exit(62);
        }
    }

    // 2) قراءة /etc/hostname من RamFs
    let open_host = VfsPathMsg::new(VFS_OP_OPEN, VFS_O_READ, b"/etc/hostname").unwrap();
    let (h_fd, _) = vfs
        .call_pod::<VfsPathMsg, VfsFdMsg>(&open_host, &[])
        .unwrap_or_else(|e| {
            tprintln!("[sys_probe] ERR: open /etc/hostname failed ({})", e);
            exit(63);
        });
    let mut rx = [0u8; 128];
    let rd_req = VfsFdMsg::new(VFS_OP_READ, h_fd.fd, 0, 0, 32);
    let rmeta = vfs.call_raw(&rd_req, &[], &mut rx).unwrap_or_else(|_| exit(64));
    let hdr_sz = core::mem::size_of::<VfsFdMsg>();
    if &rx[hdr_sz..rmeta.data_len] != b"tamra\n" {
        tprintln!("[sys_probe] ERR: unexpected /etc/hostname content");
        exit(65);
    }
    let _ = vfs
        .call_pod::<VfsFdMsg, MsgHeader>(&VfsFdMsg::new(VFS_OP_CLOSE, h_fd.fd, 0, 0, 0), &[])
        .unwrap_or_else(|_| exit(66));

    // 3) سرد /initrd (Q4RD) ورفض الكتابة عليه (EROFS)
    let mut found_vfs = false;
    let mut found_display = false;
    let mut found_input = false;
    for idx in 0..8u32 {
        let req = VfsPathMsg::new(VFS_OP_READDIR, idx, b"/initrd").unwrap();
        let Ok((de, _)) = vfs.call_pod::<VfsPathMsg, VfsDirentMsg>(&req, &[]) else {
            break;
        };
        match de.name_bytes() {
            b"vfs" => found_vfs = true,
            b"display" => found_display = true,
            b"input" => found_input = true,
            _ => {}
        }
    }
    if !(found_vfs && found_display && found_input) {
        tprintln!(
            "[sys_probe] ERR: /initrd missing entries (disp={} inp={} vfs={})",
            found_display,
            found_input,
            found_vfs
        );
        exit(67);
    }
    let ro_req = VfsPathMsg::new(VFS_OP_OPEN, VFS_O_WRITE, b"/initrd/vfs").unwrap();
    match vfs.call_pod::<VfsPathMsg, VfsFdMsg>(&ro_req, &[]) {
        Err(code) if code == VFS_ERR_EROFS => {}
        _ => {
            tprintln!("[sys_probe] ERR: expected EROFS writing to /initrd/vfs");
            exit(68);
        }
    }

    // 4) إنشاء/كتابة/إعادة قراءة/حذف داخل /tmp
    let payload = b"Tamra VFS OK";
    let cr_req =
        VfsPathMsg::new(VFS_OP_OPEN, VFS_O_READ | VFS_O_WRITE | VFS_O_CREATE, b"/tmp/hello.txt")
            .unwrap();
    let (w_fd, _) = vfs
        .call_pod::<VfsPathMsg, VfsFdMsg>(&cr_req, &[])
        .unwrap_or_else(|_| exit(69));
    let mut wr_buf = [0u8; 96];
    let wr_hdr = VfsFdMsg::new(VFS_OP_WRITE, w_fd.fd, 0, 0, payload.len() as u32);
    let hn = pack_pod(&wr_hdr, &mut wr_buf).unwrap();
    wr_buf[hn..hn + payload.len()].copy_from_slice(payload);
    let mut wrep = [0u8; 64];
    let _ = vfs
        .call_bytes(&wr_buf[..hn + payload.len()], &[], &mut wrep)
        .unwrap_or_else(|_| exit(70));
    let mut r2 = [0u8; 128];
    let r2_req = VfsFdMsg::new(VFS_OP_READ, w_fd.fd, 1, 0, 32);
    let r2m = vfs.call_raw(&r2_req, &[], &mut r2).unwrap_or_else(|_| exit(71));
    if &r2[hdr_sz..r2m.data_len] != payload {
        tprintln!("[sys_probe] ERR: /tmp/hello.txt readback mismatch");
        exit(72);
    }
    let _ = vfs
        .call_pod::<VfsFdMsg, MsgHeader>(&VfsFdMsg::new(VFS_OP_CLOSE, w_fd.fd, 0, 0, 0), &[])
        .unwrap_or_else(|_| exit(73));
    let _ = vfs
        .call_pod::<VfsPathMsg, MsgHeader>(
            &VfsPathMsg::new(VFS_OP_UNLINK, 0, b"/tmp/hello.txt").unwrap(),
            &[],
        )
        .unwrap_or_else(|_| exit(74));

    // 5) فتح مقبض مع Liveness endpoint دون إغلاقه عمداً لاختبار التنظيف عند خروج العميل
    let live = Endpoint::create().unwrap_or_else(|_| exit(75));
    let live_ro = live.mint_self(CAP_READ, 0).unwrap_or_else(|_| exit(76));
    let leak_req =
        VfsPathMsg::new(VFS_OP_OPEN, VFS_O_READ | VFS_O_CREATE, b"/tmp/leak.txt").unwrap();
    let _ = vfs
        .call_pod::<VfsPathMsg, VfsFdMsg>(&leak_req, &[live_ro.into_raw()])
        .unwrap_or_else(|_| exit(77));
    let tel = vfs.inspect().unwrap_or_else(|_| exit(78));
    tprintln!(
        "[sys_probe] VFS OK (/etc/hostname, /initrd Q4RD RO, /tmp CRUD, fds={} reads={} writes={})",
        tel.active_objects,
        tel.ops_count,
        tel.secondary_count
    );
}

fn verify_dsd_service(reg: &RegistryClient, self_pid: u64) {
    let dsd_raw = reg.wait_connect(b"dsd", 3000).unwrap_or_else(|e| {
        tprintln!("[sys_probe] ERR: wait_connect('dsd') failed ({})", e);
        exit(80);
    });
    match dsd_raw.sleep() {
        Err(code) if code == errno::EACCES => {
            tprintln!("[sys_probe] DSD SLEEP ACL OK: unprivileged sleep rejected (EACCES=-13)");
        }
        other => {
            tprintln!("[sys_probe] ERR: expected EACCES on dsd.sleep(), got {:?}", other.map(|_| ()));
            exit(81);
        }
    }
    let tel0 = dsd_raw.inspect().unwrap_or_else(|_| exit(82));
    if (tel0.power_flags & TELEMETRY_FLAG_AWAKE) == 0 || tel0.metric_aux < 3 {
        tprintln!(
            "[sys_probe] ERR: unexpected dsd inspect0 flags=0x{:x} nodes={}",
            tel0.power_flags,
            tel0.metric_aux
        );
        exit(83);
    }
    drop(dsd_raw);

    // 1) جلسة أولى: منع انتحال عقد النظام + تسجيل عقدة + بحث بالواجهة + حاجز AWAIT
    let s1 = DsdClient::connect(reg, ServiceKind::Probe).unwrap_or_else(|e| {
        tprintln!("[sys_probe] ERR: DsdClient s1 connect failed ({})", e);
        exit(84);
    });
    if s1.register_node(ServiceKind::Vfs, b"vfs", b"fake.vfs", 0) != Err(errno::EACCES) {
        tprintln!("[sys_probe] ERR: protected node hijack was not rejected with EACCES");
        exit(85);
    }
    tprintln!("[sys_probe] DSD Node ACL OK: spoofed 'vfs' registration rejected (EACCES=-13)");

    let reg_node = s1
        .register_node(ServiceKind::Probe, b"probe.worker", b"tamra.probe.v1", 0)
        .unwrap_or_else(|e| {
            tprintln!("[sys_probe] ERR: register_node probe.worker failed ({})", e);
            exit(86);
        });
    if reg_node.epoch != 1 || reg_node.pid != self_pid {
        tprintln!("[sys_probe] ERR: bad registered node epoch={} pid={}", reg_node.epoch, reg_node.pid);
        exit(87);
    }
    let found = s1.find(&[], b"tamra.probe.v1").unwrap_or_else(|_| exit(88));
    if found.name_bytes() != b"probe.worker" {
        tprintln!("[sys_probe] ERR: iface lookup mismatch");
        exit(89);
    }
    let epoch_sum = s1
        .await_ready(&[b"display", b"input", b"vfs", b"probe.worker"])
        .unwrap_or_else(|e| {
            tprintln!("[sys_probe] ERR: dsd.await_ready failed ({})", e);
            exit(90);
        });
    if epoch_sum < 4 {
        tprintln!("[sys_probe] ERR: unexpected await epoch_sum={}", epoch_sum);
        exit(91);
    }

    // 2) Pub/Sub ACL + Retained Cache + Push Wakeup بين جلستين
    let pub_err = s1.publish(b"power.sleep", b"now", 0);
    if pub_err != Err(errno::EACCES) {
        tprintln!("[sys_probe] ERR: expected EACCES publishing power.sleep, got {:?}", pub_err);
        exit(92);
    }
    tprintln!("[sys_probe] DSD Pub ACL OK: unprivileged 'power.sleep' rejected (EACCES=-13)");

    let _ = s1
        .publish(b"probe.status", b"online-v1", DSD_FLAG_RETAINED)
        .unwrap_or_else(|_| exit(93));

    let s2 = DsdClient::connect(reg, ServiceKind::App).unwrap_or_else(|_| exit(94));
    let sub1 = s2
        .subscribe(b"probe.*", DSD_SUB_RETAINED, DSD_OVERFLOW_DROP_OLDEST)
        .unwrap_or_else(|_| exit(95));
    if sub1.retained_queued != 1 {
        tprintln!("[sys_probe] ERR: expected 1 retained event, got {}", sub1.retained_queued);
        exit(96);
    }
    let ev = s2.wait_event(1_000_000_000).unwrap_or_else(|_| exit(97));
    if ev.topic_bytes() != b"probe.status" || ev.payload_bytes() != b"online-v1" {
        tprintln!("[sys_probe] ERR: unexpected retained event payload");
        exit(98);
    }
    let sub2 = s2
        .subscribe(b"svc.vfs.ready", DSD_SUB_RETAINED, DSD_OVERFLOW_DROP_OLDEST)
        .unwrap_or_else(|_| exit(99));
    if sub2.retained_queued == 0 || s2.poll_event().unwrap_or(None).is_none() {
        tprintln!("[sys_probe] ERR: missing auto-synced svc.vfs.ready retained event");
        exit(100);
    }

    // 3) نفق الذاكرة المشتركة المباشر ثنائي الاتجاه (DirectLane + Waitset Doorbell + Ring Wraparound)
    let lane_id = s2
        .open_lane_async(&[], b"tamra.probe.v1", 1, true)
        .unwrap_or_else(|e| {
            tprintln!("[sys_probe] ERR: open_lane_async failed ({})", e);
            exit(101);
        });
    let (offer, srv_lane) = s1
        .poll_lane_offer()
        .unwrap_or_else(|_| exit(102))
        .unwrap_or_else(|| exit(103));
    if offer.lane_id != lane_id {
        tprintln!("[sys_probe] ERR: lane_id mismatch");
        exit(104);
    }
    s1.accept_lane(lane_id, true).unwrap_or_else(|_| exit(105));
    let cli_lane = s2.claim_lane(lane_id).unwrap_or_else(|_| exit(106));

    let ws = Waitset::create().unwrap_or_else(|_| exit(107));
    ws.add_endpoint(srv_lane.bell_rx_cap(), 0x900)
        .unwrap_or_else(|_| exit(108));

    let mut pkt = [0u8; 120];
    let mut rx_buf = [0u8; 160];
    let mut total_echoed: u32 = 0;

    for wave in 0..4u32 {
        if !srv_lane.rx_ring().unwrap().arm_bell_if_empty() {
            tprintln!("[sys_probe] ERR: rx ring unexpectedly non-empty before wave {}", wave);
            exit(109);
        }
        for step in 0..16u32 {
            let seq = wave * 16 + step;
            pkt[0..4].copy_from_slice(&seq.to_le_bytes());
            pkt[4..120].fill((seq & 0xFF) as u8);
            cli_lane.send_frame(0x90, seq, &pkt).unwrap_or_else(|e| {
                tprintln!("[sys_probe] ERR: lane send failed at seq={} ({})", seq, e);
                exit(110);
            });
        }
        let mut wev = [UserWaitEvent::zeroed(); 4];
        let wn = ws.wait(&mut wev, 1_000_000_000).unwrap_or_else(|e| {
            tprintln!("[sys_probe] ERR: lane Waitset bell timeout ({})", e);
            exit(111);
        });
        if !wev[..wn]
            .iter()
            .any(|e| e.key == 0x900 && (e.events & EVT_READABLE) != 0)
        {
            tprintln!("[sys_probe] ERR: expected EVT_READABLE doorbell wakeup on key 0x900");
            exit(112);
        }
        srv_lane.drain_bell();

        for step in 0..16u32 {
            let expected = wave * 16 + step;
            let hdr = srv_lane
                .recv_frame(&mut rx_buf)
                .unwrap_or_else(|_| exit(113))
                .unwrap_or_else(|| exit(114));
            let got_seq = u32::from_le_bytes([rx_buf[0], rx_buf[1], rx_buf[2], rx_buf[3]]);
            if hdr.op != 0x90 || hdr.len != 120 || got_seq != expected {
                tprintln!("[sys_probe] ERR: rx seq mismatch {} != {}", got_seq, expected);
                exit(115);
            }
            srv_lane
                .send_frame(0x91, expected, &rx_buf[..4])
                .unwrap_or_else(|_| exit(116));
            let echo_hdr = cli_lane
                .wait_frame(1_000_000_000, &mut rx_buf)
                .unwrap_or_else(|_| exit(117));
            let echo_seq = u32::from_le_bytes([rx_buf[0], rx_buf[1], rx_buf[2], rx_buf[3]]);
            if echo_hdr.op != 0x91 || echo_seq != expected {
                tprintln!("[sys_probe] ERR: echo seq mismatch {} != {}", echo_seq, expected);
                exit(118);
            }
            total_echoed += 1;
        }
    }

    s2.close_lane(lane_id).unwrap_or_else(|_| exit(119));
    drop(cli_lane);
    drop(srv_lane);
    drop(s2);
    drop(s1);

    // 4) إعادة التسجيل بعد الإغلاق -> ارتفاع Epoch + اختبار DynamicClient
    libtamra::boot::sleep_ns(10_000_000);
    let s3 = DsdClient::connect(reg, ServiceKind::Probe).unwrap_or_else(|_| exit(120));
    let reg2 = s3
        .register_node(ServiceKind::Probe, b"probe.worker", b"tamra.probe.v1", 0)
        .unwrap_or_else(|_| exit(121));
    if reg2.epoch != 2 {
        tprintln!("[sys_probe] ERR: expected restarted probe.worker epoch=2, got {}", reg2.epoch);
        exit(122);
    }

    let mut dyn_vfs = DynamicClient::connect(reg, Some(&s3), b"vfs", &[], 3000)
        .unwrap_or_else(|_| exit(123));
    let vfs_tel = dyn_vfs.inspect_auto(reg, Some(&s3)).unwrap_or_else(|_| exit(124));
    let _ = dyn_vfs.rebind(reg, Some(&s3), 3000).unwrap_or_else(|_| exit(125));

    // 5) توصيل فعلي بين حاويات مختلفة تماماً (`PID != PID` و`CR3 != CR3`) عبر `dsd`
    // 5-أ: Pub/Sub عبر 3 حاويات: `input` -> `dsd` -> `sys_probe`
    let _ = s3.await_ready(&[b"input", b"vfs"]).unwrap_or_else(|_| exit(128));
    let in_sub = s3
        .subscribe(b"input.*", DSD_SUB_RETAINED, DSD_OVERFLOW_DROP_OLDEST)
        .unwrap_or_else(|_| exit(129));
    if in_sub.retained_queued == 0 {
        tprintln!("[sys_probe] ERR: expected retained message from 'input' container");
        exit(130);
    }
    let in_ev = s3.wait_event(1_000_000_000).unwrap_or_else(|_| exit(131));
    if in_ev.topic_bytes() != b"input.status" || in_ev.payload_bytes() != b"kbd+mouse ready" {
        tprintln!("[sys_probe] ERR: unexpected message from input container");
        exit(132);
    }
    let in_msg_str = core::str::from_utf8(in_ev.payload_bytes()).unwrap_or("?");
    tprintln!(
        "[sys_probe] Cross-PID Pub/Sub OK (input -> dsd -> sys_probe): 'input.status' = '{}'",
        in_msg_str
    );

    // 5-ب: نفق ذاكرة مشتركة مباشر `DirectLane` بين حاويتين (`sys_probe` <-> `vfs`) عبر `dsd`
    let vfs_lane = s3
        .open_lane(b"vfs", b"tamra.vfs.v1", 1, true)
        .unwrap_or_else(|e| {
            tprintln!("[sys_probe] ERR: cross-PID open_lane('vfs') failed ({})", e);
            exit(133);
        });
    tprintln!(
        "[sys_probe] -> vfs (Cross-PID DirectLane#{}) tx: '/etc/hostname'",
        vfs_lane.lane_id()
    );
    vfs_lane
        .send_frame(VFS_OP_READ, 1, b"/etc/hostname")
        .unwrap_or_else(|_| exit(134));
    let mut vfs_rx = [0u8; 256];
    let h1 = vfs_lane
        .wait_frame(1_000_000_000, &mut vfs_rx)
        .unwrap_or_else(|_| exit(135));
    let got1 = &vfs_rx[..(h1.len as usize).min(vfs_rx.len())];
    if h1.op != VFS_OP_READ || got1 != b"tamra\n" {
        tprintln!("[sys_probe] ERR: cross-PID DirectLane /etc/hostname mismatch");
        exit(136);
    }
    tprintln!(
        "[sys_probe] <- vfs (Cross-PID DirectLane#{}) rx {}B: '{}'",
        vfs_lane.lane_id(),
        got1.len(),
        core::str::from_utf8(got1).unwrap_or("?").trim_end_matches('\n')
    );

    vfs_lane
        .send_frame(VFS_OP_READ, 2, b"/etc/os-release")
        .unwrap_or_else(|_| exit(137));
    let h2 = vfs_lane
        .wait_frame(1_000_000_000, &mut vfs_rx)
        .unwrap_or_else(|_| exit(138));
    let got2 = &vfs_rx[..(h2.len as usize).min(vfs_rx.len())];
    if h2.op != VFS_OP_READ || !got2.starts_with(b"NAME=Tamra OS\n") {
        tprintln!("[sys_probe] ERR: cross-PID DirectLane /etc/os-release mismatch");
        exit(139);
    }
    tprintln!(
        "[sys_probe] <- vfs (Cross-PID DirectLane#{}) rx /etc/os-release {}B OK",
        vfs_lane.lane_id(),
        got2.len()
    );

    let vfs_lane_id = vfs_lane.lane_id();
    drop(vfs_lane);
    let _ = s3.close_lane(vfs_lane_id);

    let dsd_chk = reg.wait_connect(b"dsd", 3000).unwrap_or_else(|_| exit(126));
    let dsd_tel = dsd_chk.inspect().unwrap_or_else(|_| exit(127));
    tprintln!(
        "[sys_probe] DSD OK (await_sum={}, lane_echo={}, probe_epoch={}, dyn_vfs_rebinds={}, vfs_ops={}, dsd_ops={}, dsd_pub={})",
        epoch_sum,
        total_echoed,
        reg2.epoch,
        dyn_vfs.rebinds(),
        vfs_tel.ops_count,
        dsd_tel.ops_count,
        dsd_tel.secondary_count
    );
}

fn probe_main(ctx: &ServiceCtx) -> ! {
    tprintln!(
        "[sys_probe] started pid={} attempt={} flags=0x{:x}",
        ctx.self_pid,
        ctx.arg0,
        ctx.flags
    );

    let reg = RegistryClient::from_ctx(ctx).unwrap_or_else(|e| {
        tprintln!("[sys_probe] ERR: registry ctx ({})", e);
        exit(10);
    });

    // المحاولة الثانية بعد إعادة التشغيل التلقائي من مدير الخدمات `init`
    if ctx.arg0 >= 1 {
        let st = reg.query_status(b"sys_probe").unwrap_or_else(|e| {
            tprintln!("[sys_probe] ERR: status query on attempt=1 failed ({})", e);
            exit(11);
        });
        if st.restarts < 1 {
            tprintln!("[sys_probe] ERR: expected restarts >= 1, got {}", st.restarts);
            exit(12);
        }
        tprintln!(
            "[sys_probe] Supervisor auto-restart verified (attempt={}, restarts={}, pid={}) OK",
            ctx.arg0,
            st.restarts,
            st.pid
        );
        verify_display_service(&reg);
        verify_input_service(&reg);
        verify_vfs_service(&reg);
        verify_dsd_service(&reg, ctx.self_pid);
        exit(0);
    }

    let ping_rep = reg.ping().unwrap_or_else(|e| {
        tprintln!("[sys_probe] ERR: PING failed ({})", e);
        exit(2);
    });
    let my_badge = ping_rep.badge;
    tprintln!(
        "[sys_probe] PING OK: pid={} badge={} services={}",
        ping_rep.pid,
        my_badge,
        ping_rep.count_or_extra
    );

    let mut server = ServiceServer::publish(&reg, b"sys_probe", ServiceKind::Probe)
        .unwrap_or_else(|e| {
            tprintln!("[sys_probe] ERR: ServiceServer::publish failed ({})", e);
            exit(3);
        });

    let st = reg.query_status(b"sys_probe").unwrap_or_else(|e| {
        tprintln!("[sys_probe] ERR: REG_OP_STATUS failed ({})", e);
        exit(4);
    });
    if st.state != ServiceState::Ready as u8 || st.published != 1 {
        exit(5);
    }

    match reg.stop_service(b"sys_probe") {
        Err(code) if code == errno::EACCES => {
            tprintln!("[sys_probe] ACL check OK: unprivileged STOP rejected (EACCES=-13)");
        }
        other => {
            tprintln!("[sys_probe] ERR: ACL check failed: {:?}", other);
            exit(6);
        }
    }

    let cli = reg.connect(b"sys_probe").unwrap_or_else(|_| exit(7));
    let req_msg = MsgHeader::new(PROBE_OP_ECHO, 123);
    cli.send_pod(&req_msg, &[]).unwrap_or_else(|_| exit(8));

    let mut handled = false;
    let _ = server.dispatch_once(500_000_000, |ev| {
        if let ServerEvent::Request { op, meta, .. } = ev {
            if op == PROBE_OP_ECHO && meta.badge == (BADGE_CLIENT_PREFIX | my_badge) {
                handled = true;
                tprintln!(
                    "[sys_probe] tamra_ipc ServiceServer roundtrip OK (badge=0x{:x})",
                    meta.badge
                );
            }
        }
    });
    if !handled {
        exit(9);
    }

    drop(cli);
    drop(server);

    tprintln!("[sys_probe] simulating crash (exit=42) to test Supervisor auto-restart...");
    exit(42)
}

service_entry!(probe_main);
