//! جدول مقابض الملفات المفتوحة (File Descriptor Table)
//!
//! حدّ أقصى 8 ملفات مفتوحة في آن واحد — ثابت بلا heap.
//! handle_id: رقم من 0..7 يُعاد للطالب ويُستخدم في READ/STAT/CLOSE.

use crate::ramfs::RamFile;

pub const MAX_HANDLES: usize = 8;

struct FileHandle {
    /// None = مقبض فارغ، Some = ملف مفتوح
    file:   Option<&'static RamFile>,
    offset: u32,  // موضع القراءة الحالي (محجوز — Phase 3)
}

impl FileHandle {
    const fn empty() -> Self {
        FileHandle { file: None, offset: 0 }
    }
}

static mut HANDLES: [FileHandle; MAX_HANDLES] = {
    const EMPTY: FileHandle = FileHandle::empty();
    [EMPTY; MAX_HANDLES]
};

/// فتح ملف → يُعيد handle_id (0..7) أو None لو الجدول ممتلئ
pub fn open(file: &'static RamFile) -> Option<u8> {
    #[allow(static_mut_refs)]
    unsafe {
        for (i, h) in HANDLES.iter_mut().enumerate() {
            if h.file.is_none() {
                h.file   = Some(file);
                h.offset = 0;
                return Some(i as u8);
            }
        }
    }
    None
}

/// قراءة من مقبض: ينسخ بيانات في dst بدءاً من offset
/// يُعيد عدد البايتات المنسوخة فعلياً (0 = خطأ أو نهاية الملف)
pub fn read(handle_id: u8, offset: u32, dst: &mut [u8]) -> u32 {
    if handle_id as usize >= MAX_HANDLES { return 0; }

    #[allow(static_mut_refs)]
    unsafe {
        let h = &HANDLES[handle_id as usize];
        match h.file {
            None => 0,
            Some(file) => {
                let data  = file.data;
                let start = offset as usize;
                if start >= data.len() { return 0; }

                let available = &data[start..];
                let copy_len  = available.len().min(dst.len());
                dst[..copy_len].copy_from_slice(&available[..copy_len]);
                copy_len as u32
            }
        }
    }
}

/// إغلاق مقبض وتحريره
pub fn close(handle_id: u8) {
    if handle_id as usize >= MAX_HANDLES { return; }
    #[allow(static_mut_refs)]
    unsafe {
        HANDLES[handle_id as usize].file   = None;
        HANDLES[handle_id as usize].offset = 0;
    }
}

/// فحص صلاحية مقبض
#[allow(dead_code)]
pub fn is_valid(handle_id: u8) -> bool {
    if handle_id as usize >= MAX_HANDLES { return false; }
    unsafe { HANDLES[handle_id as usize].file.is_some() }
}
