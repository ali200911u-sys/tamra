// SPDX-License-Identifier: LicenseRef-Custom
// Copyright (c) 2026 Qtoom & Ameen. All rights reserved.

//! إدارة الذاكرة الافتراضية، مخصّص الكومة العام (`GlobalAlloc`)، وكائنات `SHM`.

use core::alloc::{GlobalAlloc, Layout};
use core::ptr::NonNull;
use qet4_abi::errno;
use qet4_abi::layout::PAGE_SIZE;
use qet4_abi::syscall::{
    PROT_LAZY, PROT_READ, PROT_WRITE, SYS_CAP_CLOSE, SYS_MMAP, SYS_MPROTECT, SYS_MUNMAP,
    SYS_SHM_CREATE, SYS_SHM_MAP, SYS_SHM_UNMAP,
};

use crate::sync::FutexLock;
use crate::syscall::{decode_u64, decode_unit, syscall1, syscall2, syscall4, syscall6, SysResult};

pub fn mmap(addr_hint: u64, size: usize, prot: u64) -> SysResult<u64> {
    if size == 0 {
        return Err(errno::EINVAL);
    }
    // SAFETY: Invoking `SYS_MMAP(addr_hint, size, prot)`.
    let raw = unsafe { syscall4(SYS_MMAP, addr_hint, size as u64, prot, 0) };
    decode_u64(raw)
}

pub fn munmap(addr: u64, size: usize) -> SysResult<()> {
    // SAFETY: Caller relinquishes mapped user range `[addr..addr+size)`.
    decode_unit(unsafe { syscall2(SYS_MUNMAP, addr, size as u64) })
}

pub fn mprotect(addr: u64, size: usize, prot: u64) -> SysResult<()> {
    // SAFETY: Updating protection flags on validated user range `[addr..addr+size)`.
    decode_unit(unsafe { syscall4(SYS_MPROTECT, addr, size as u64, prot, 0) })
}

#[inline]
const fn align_up(val: usize, align: usize) -> Option<usize> {
    let mask = align.saturating_sub(1);
    match val.checked_add(mask) {
        Some(v) => Some(v & !mask),
        None => None,
    }
}

const ARENA_MIN_BYTES: usize = 64 * 1024;
const LARGE_ALLOC_THRESHOLD: usize = 64 * 1024;
const MIN_FREE_BLOCK: usize = 32;

#[repr(C)]
struct AllocMeta {
    raw_addr: usize,
    raw_size: usize,
}

#[repr(C)]
struct FreeNode {
    size: usize,
    next: Option<NonNull<FreeNode>>,
}

struct HeapInner {
    head: Option<NonNull<FreeNode>>,
    total_mapped: usize,
}

// SAFETY: Only mutated while holding `TamraAllocator::lock`.
unsafe impl Send for HeapInner {}

impl HeapInner {
    const fn new() -> Self {
        Self {
            head: None,
            total_mapped: 0,
        }
    }

    fn insert_and_coalesce(&mut self, addr: usize, size: usize) {
        if size < MIN_FREE_BLOCK {
            return;
        }
        // SAFETY: `[addr..addr+size)` is a valid unused block owned by the allocator.
        let mut node_ptr = unsafe { NonNull::new_unchecked(addr as *mut FreeNode) };
        let mut prev: Option<NonNull<FreeNode>> = None;
        let mut cur = self.head;

        while let Some(c) = cur {
            if c.as_ptr() as usize > addr {
                break;
            }
            prev = cur;
            // SAFETY: `c` points to an initialized node on the allocator free list.
            cur = unsafe { c.as_ref().next };
        }

        // SAFETY: Writing free node header inside newly returned block `addr`.
        unsafe {
            *node_ptr.as_ptr() = FreeNode { size, next: cur };
        }

        if let Some(mut p) = prev {
            // SAFETY: Linking predecessor `p` to `node_ptr`.
            unsafe {
                p.as_mut().next = Some(node_ptr);
            }
        } else {
            self.head = Some(node_ptr);
        }

        // Merge with next block if immediately contiguous.
        if let Some(n) = cur {
            let n_addr = n.as_ptr() as usize;
            // SAFETY: Reading sizes/next pointers of adjacent list nodes.
            unsafe {
                if addr + node_ptr.as_ref().size == n_addr {
                    node_ptr.as_mut().size += n.as_ref().size;
                    node_ptr.as_mut().next = n.as_ref().next;
                }
            }
        }

        // Merge predecessor with `node_ptr` if immediately contiguous.
        if let Some(mut p) = prev {
            let p_addr = p.as_ptr() as usize;
            // SAFETY: Reading/updating adjacent list node `p`.
            unsafe {
                if p_addr + p.as_ref().size == addr {
                    p.as_mut().size += node_ptr.as_ref().size;
                    p.as_mut().next = node_ptr.as_ref().next;
                }
            }
        }
    }

    fn alloc_from_list(&mut self, req_size: usize, align: usize) -> Option<*mut u8> {
        let mut prev: Option<NonNull<FreeNode>> = None;
        let mut cur = self.head;
        let effective_align = align.max(16);
        let eff_size = req_size.max(16);

        while let Some(c) = cur {
            let block_addr = c.as_ptr() as usize;
            // SAFETY: Reading active `FreeNode` fields inside free list lock.
            let (block_size, next) = unsafe { (c.as_ref().size, c.as_ref().next) };

            if let Some(payload_addr) = align_up(block_addr + 16, effective_align) {
                if let Some(end_needed) = payload_addr.checked_add(eff_size) {
                    if let Some(total_needed) = align_up(end_needed - block_addr, 16) {
                        if block_size >= total_needed {
                            // Unlink `c`.
                            if let Some(mut p) = prev {
                                // SAFETY: Updating previous free node link.
                                unsafe {
                                    p.as_mut().next = next;
                                }
                            } else {
                                self.head = next;
                            }

                            let mut used_size = total_needed;
                            let rem = block_size - total_needed;
                            if rem >= MIN_FREE_BLOCK {
                                self.insert_and_coalesce(block_addr + total_needed, rem);
                            } else {
                                used_size = block_size;
                            }

                            let meta_ptr = (payload_addr - core::mem::size_of::<AllocMeta>()) as *mut AllocMeta;
                            // SAFETY: `meta_ptr` lies strictly inside `[block_addr..payload_addr)` (at least 16 bytes).
                            unsafe {
                                meta_ptr.write(AllocMeta {
                                    raw_addr: block_addr,
                                    raw_size: used_size,
                                });
                            }
                            return Some(payload_addr as *mut u8);
                        }
                    }
                }
            }

            prev = cur;
            cur = next;
        }
        None
    }

    fn grow(&mut self, min_bytes: usize) -> bool {
        let map_bytes = match align_up(min_bytes.max(ARENA_MIN_BYTES), PAGE_SIZE as usize) {
            Some(v) => v,
            None => return false,
        };
        let Ok(vaddr) = mmap(0, map_bytes, PROT_READ | PROT_WRITE | PROT_LAZY) else {
            return false;
        };
        self.total_mapped = self.total_mapped.saturating_add(map_bytes);
        self.insert_and_coalesce(vaddr as usize, map_bytes);
        true
    }
}

/// مخصّص ذاكرة ديناميكي عالمي لخدمات وتطبيقات تمرة يعتمد على `SYS_MMAP`.
pub struct TamraAllocator {
    inner: FutexLock<HeapInner>,
}

impl TamraAllocator {
    pub const fn new() -> Self {
        Self {
            inner: FutexLock::new(HeapInner::new()),
        }
    }

    pub fn mapped_bytes(&self) -> usize {
        self.inner.lock().total_mapped
    }
}

// SAFETY: Synchronized via `FutexLock`, returns properly aligned non-overlapping allocations from `SYS_MMAP`.
unsafe impl GlobalAlloc for TamraAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        if layout.size() == 0 {
            return layout.align() as *mut u8;
        }
        let eff_align = layout.align().max(16);
        let eff_size = layout.size().max(16);

        // Dedicated large allocations bypass the shared arena and unmap cleanly on `dealloc`.
        if eff_size >= LARGE_ALLOC_THRESHOLD && eff_align <= PAGE_SIZE as usize {
            let need = match align_up(eff_size + PAGE_SIZE as usize, PAGE_SIZE as usize) {
                Some(n) => n,
                None => return core::ptr::null_mut(),
            };
            let Ok(base) = mmap(0, need, PROT_READ | PROT_WRITE | PROT_LAZY) else {
                return core::ptr::null_mut();
            };
            let base_usize = base as usize;
            let payload_addr = base_usize + eff_align;
            let meta_ptr = (payload_addr - core::mem::size_of::<AllocMeta>()) as *mut AllocMeta;
            // SAFETY: `[base_usize..base_usize+eff_align)` has at least `16` bytes for `AllocMeta`.
            unsafe {
                meta_ptr.write(AllocMeta {
                    raw_addr: base_usize,
                    raw_size: need,
                });
            }
            return payload_addr as *mut u8;
        }

        let mut guard = self.inner.lock();
        if let Some(p) = guard.alloc_from_list(layout.size(), layout.align()) {
            return p;
        }
        let needed = eff_size.saturating_add(eff_align).saturating_add(32);
        if !guard.grow(needed) {
            return core::ptr::null_mut();
        }
        guard
            .alloc_from_list(layout.size(), layout.align())
            .unwrap_or(core::ptr::null_mut())
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        if layout.size() == 0 || ptr.is_null() {
            return;
        }
        let meta_ptr = (ptr as usize - core::mem::size_of::<AllocMeta>()) as *const AllocMeta;
        // SAFETY: Matching `alloc` always wrote `AllocMeta` immediately preceding `ptr`.
        let meta = unsafe { meta_ptr.read() };

        if meta.raw_size >= LARGE_ALLOC_THRESHOLD
            && layout.size().max(16) >= LARGE_ALLOC_THRESHOLD
            && layout.align().max(16) <= PAGE_SIZE as usize
            && (meta.raw_addr & (PAGE_SIZE as usize - 1)) == 0
        {
            let _ = munmap(meta.raw_addr as u64, meta.raw_size);
            return;
        }

        let mut guard = self.inner.lock();
        guard.insert_and_coalesce(meta.raw_addr, meta.raw_size);
    }
}

/// منطقة ذاكرة مشتركة مُدارة بقدرة [`CapType::ShmHandle`](qet4_abi::syscall::CAP_TYPE_SHM).
pub struct ShmRegion {
    cap_slot: u64,
    mapped_virt: Option<u64>,
}

impl ShmRegion {
    pub fn create(pages: usize) -> SysResult<Self> {
        if pages == 0 {
            return Err(errno::EINVAL);
        }
        // SAFETY: Invoking `SYS_SHM_CREATE(pages)`.
        let cap_slot = decode_u64(unsafe { syscall1(SYS_SHM_CREATE, pages as u64) })?;
        Ok(Self {
            cap_slot,
            mapped_virt: None,
        })
    }

    pub const fn from_cap(cap_slot: u64) -> Self {
        Self {
            cap_slot,
            mapped_virt: None,
        }
    }

    pub const fn cap_slot(&self) -> u64 {
        self.cap_slot
    }

    pub fn map_range(
        &mut self,
        writable: bool,
        page_offset: u64,
        map_pages: u64,
    ) -> SysResult<u64> {
        let flags = if writable { PROT_WRITE } else { 0 };
        // SAFETY: Invoking `SYS_SHM_MAP(cap_slot, 0, flags, page_offset, map_pages)`.
        let vaddr = decode_u64(unsafe {
            syscall6(
                SYS_SHM_MAP,
                self.cap_slot,
                0,
                flags,
                page_offset,
                map_pages,
                0,
            )
        })?;
        self.mapped_virt = Some(vaddr);
        Ok(vaddr)
    }

    pub fn map_all(&mut self, writable: bool) -> SysResult<u64> {
        self.map_range(writable, 0, 0)
    }

    pub fn unmap(&mut self) -> SysResult<()> {
        if self.mapped_virt.take().is_some() {
            // SAFETY: Unmapping caller's attachment to `self.cap_slot`.
            decode_unit(unsafe { syscall1(SYS_SHM_UNMAP, self.cap_slot) })?;
        }
        Ok(())
    }

    pub fn mapped_addr(&self) -> Option<u64> {
        self.mapped_virt
    }
}

impl Drop for ShmRegion {
    fn drop(&mut self) {
        let _ = self.unmap();
        if self.cap_slot != u64::MAX {
            // SAFETY: Closing owned `ShmHandle` capability slot on drop.
            let _ = unsafe { syscall1(SYS_CAP_CLOSE, self.cap_slot) };
            self.cap_slot = u64::MAX;
        }
    }
}
