pub mod vmm;
pub mod heap;

/// # مدير الذاكرة الفيزيائية (Physical Memory Manager)
///
/// ## ما هي الذاكرة الفيزيائية؟
/// كل نظام تشغيل يجب أن يعرف: أي منطقة من الـ RAM متاحة؟ أيها للـ BIOS؟
/// أيها يحتله الكرنل نفسه؟
///
/// ## الـ Bitmap Allocator
/// كل bit في مصفوفة يمثل صفحة واحدة (4KB).
/// - bit = 0 → الصفحة متاحة (free)
/// - bit = 1 → الصفحة محجوزة (used)

use core::sync::atomic::{AtomicU64, Ordering};

pub const PAGE_SIZE: usize = 4096;

// أقصى ذاكرة ندعمها: 512MB → 131072 صفحة → 2048 عنصر u64
const MAX_PAGES: usize = 32768;  // 128MB كافية لمحاكي QEMU
const BITMAP_SIZE: usize = MAX_PAGES / 64; // 512 entries = 4KB فقط

const ZERO: AtomicU64 = AtomicU64::new(0);
static BITMAP: [AtomicU64; BITMAP_SIZE] = [ZERO; BITMAP_SIZE];

static TOTAL_FRAMES: AtomicU64 = AtomicU64::new(0);
static FREE_FRAMES: AtomicU64 = AtomicU64::new(0);

// ── هياكل بيانات Multiboot2 ──────────────────────────────────────────

#[repr(C)]
pub struct Mb2Info {
    pub total_size: u32,
    pub reserved: u32,
}

#[repr(C)]
pub struct Mb2Tag {
    pub tag_type: u32,
    pub size: u32,
}

#[repr(C)]
pub struct Mb2MemoryMapTag {
    pub tag_type: u32,
    pub size: u32,
    pub entry_size: u32,
    pub entry_version: u32,
}

#[repr(C)]
pub struct Mb2MemMapEntry {
    pub base_addr: u64,
    pub length: u64,
    pub entry_type: u32,
    pub reserved: u32,
}

// ── عمليات الـ Bitmap الداخلية ───────────────────────────────────────

fn mark_used(frame: usize) {
    if frame >= MAX_PAGES { return; }
    BITMAP[frame / 64].fetch_or(1u64 << (frame % 64), Ordering::Relaxed);
}

fn mark_free(frame: usize) {
    if frame >= MAX_PAGES { return; }
    BITMAP[frame / 64].fetch_and(!(1u64 << (frame % 64)), Ordering::Relaxed);
}

fn is_used(frame: usize) -> bool {
    if frame >= MAX_PAGES { return true; }
    (BITMAP[frame / 64].load(Ordering::Relaxed) >> (frame % 64)) & 1 == 1
}

// ── الواجهة العامة (Public API) ──────────────────────────────────────

/// تهيئة الـ PMM بقراءة Memory Map من Multiboot2
pub unsafe fn init(mb2_ptr: u64) {
    // حجز كل شيء أولاً، ثم نحرر المتاح فقط
    for entry in BITMAP.iter() {
        entry.store(u64::MAX, Ordering::Relaxed);
    }

    let mb2_info = &*(mb2_ptr as *const Mb2Info);
    let total_size = mb2_info.total_size as usize;
    let mut offset: usize = 8;

    while offset < total_size {
        let tag_ptr = (mb2_ptr as usize + offset) as *const Mb2Tag;
        let tag = &*tag_ptr;
        if tag.tag_type == 0 { break; }

        if tag.tag_type == 6 {
            process_memory_map(tag_ptr as u64);
        }

        offset += ((tag.size as usize) + 7) & !7;
    }

    // حجز أول 1MB للـ BIOS
    for f in 0..(0x100000 / PAGE_SIZE) { mark_used(f); }

    // حجز مكان الكرنل (1MB → 4MB)
    for f in (0x100000 / PAGE_SIZE)..(0x400000 / PAGE_SIZE) { mark_used(f); }

    // إحصاء الإطارات
    let mut free_count = 0u64;
    for i in 0..BITMAP_SIZE {
        let bits = BITMAP[i].load(Ordering::Relaxed);
        free_count += bits.count_zeros() as u64;
    }
    TOTAL_FRAMES.store((BITMAP_SIZE * 64) as u64, Ordering::Relaxed);
    FREE_FRAMES.store(free_count, Ordering::Relaxed);
}

unsafe fn process_memory_map(tag_ptr: u64) {
    let tag = &*(tag_ptr as *const Mb2MemoryMapTag);
    let entry_size = tag.entry_size as usize;
    let entries_count = (tag.size as usize - 16) / entry_size;
    let entries_start = tag_ptr as usize + 16;

    for i in 0..entries_count {
        let entry = &*((entries_start + i * entry_size) as *const Mb2MemMapEntry);
        if entry.entry_type == 1 {
            let start = (entry.base_addr as usize + PAGE_SIZE - 1) / PAGE_SIZE;
            let end   = (entry.base_addr + entry.length) as usize / PAGE_SIZE;
            for frame in start..end.min(MAX_PAGES) {
                mark_free(frame);
            }
        }
    }
}

/// تخصيص إطار ذاكرة فيزيائية حرة، يُرجع العنوان الفيزيائي أو None
pub fn alloc_frame() -> Option<u64> {
    for (idx, entry) in BITMAP.iter().enumerate() {
        let bits = entry.load(Ordering::Relaxed);
        if bits == u64::MAX { continue; }

        let free_bit = bits.trailing_ones() as usize;
        let frame = idx * 64 + free_bit;
        if frame >= MAX_PAGES { break; }

        let mask = 1u64 << free_bit;
        if entry.fetch_or(mask, Ordering::AcqRel) & mask == 0 {
            FREE_FRAMES.fetch_sub(1, Ordering::Relaxed);
            return Some((frame * PAGE_SIZE) as u64);
        }
    }
    None
}

/// تحرير إطار ذاكرة فيزيائية
pub unsafe fn dealloc_frame(addr: u64) {
    let frame = (addr as usize) / PAGE_SIZE;
    if !is_used(frame) { return; }
    mark_free(frame);
    FREE_FRAMES.fetch_add(1, Ordering::Relaxed);
}

pub fn free_frames() -> u64 { FREE_FRAMES.load(Ordering::Relaxed) }
pub fn total_frames() -> u64 { TOTAL_FRAMES.load(Ordering::Relaxed) }
pub fn free_mb() -> u64 { free_frames() * PAGE_SIZE as u64 / (1024 * 1024) }
