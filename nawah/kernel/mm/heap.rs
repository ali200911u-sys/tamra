/// # مخصص الكومة (Kernel Heap Allocator)
///
/// ## الخوارزمية: Linked-List Free-List مع Coalescing
///
/// كل كتلة حرة تحتوي:
/// ```text
/// +------------------+
/// | size: usize      |  ← حجم هذه الكتلة (شامل الـ header)
/// | next: *mut Node  |  ← مؤشر للكتلة الحرة التالية
/// +------------------+
/// | ... مساحة حرة .. |
/// +------------------+
/// ```
///
/// ## الحماية من المقاطعات
/// المخصص محمي بـ `spin::Mutex` لمنع التزامن.
/// بالإضافة لذلك، نعطل المقاطعات (`cli`) أثناء العمليات الحرجة
/// لمنع إعادة الدخول (reentrancy) إذا معالج مقاطعة حاول يخصص ذاكرة.
///
/// ## دمج الكتل (Coalescing)
/// عند تحرير كتلة، نفحص الكتل المجاورة في القائمة.
/// إذا كانت متجاورة بالذاكرة، ندمجها لكتلة أكبر واحدة.
/// بدون هذا، الكومة تتفتت (fragmentation) بسرعة.

use core::alloc::{GlobalAlloc, Layout};
use core::ptr;
use spin::Mutex;
use super::vmm;

/// عنوان بداية الكومة — في منطقة عالية بعيدة عن الـ Identity Map
pub const HEAP_START: u64 = 0x4444_4444_0000;

/// حجم الكومة الأولي: 256KB (64 صفحة)
pub const HEAP_INITIAL_SIZE: usize = 256 * 1024;

/// الحد الأدنى لحجم الكتلة (يجب أن يكفي لـ Node header)
const MIN_BLOCK_SIZE: usize = core::mem::size_of::<FreeNode>();

// ── هياكل البيانات ─────────────────────────────────────────────────

/// عقدة في القائمة المترابطة للكتل الحرة
#[repr(C)]
struct FreeNode {
    size: usize,          // حجم الكتلة الكامل (header + data)
    next: *mut FreeNode,  // الكتلة الحرة التالية (null = آخر كتلة)
}

/// المخصص الرئيسي
pub struct LinkedListAllocator {
    head: *mut FreeNode,
}

unsafe impl Send for LinkedListAllocator {}

impl LinkedListAllocator {
    /// إنشاء مخصص فارغ
    pub const fn new() -> Self {
        LinkedListAllocator { head: ptr::null_mut() }
    }

    /// تهيئة المخصص بمنطقة ذاكرة
    ///
    /// # Safety
    /// المنطقة يجب أن تكون مربوطة (mapped) وقابلة للكتابة
    pub unsafe fn init(&mut self, start: usize, size: usize) {
        let node = start as *mut FreeNode;
        (*node).size = size;
        (*node).next = ptr::null_mut();
        self.head = node;
    }

    /// تخصيص كتلة بحجم ومحاذاة معينين
    fn alloc_inner(&mut self, layout: Layout) -> *mut u8 {
        let size = layout.size().max(MIN_BLOCK_SIZE);
        let align = layout.align().max(core::mem::align_of::<FreeNode>());

        let mut prev: *mut FreeNode = ptr::null_mut();
        let mut current = self.head;

        while !current.is_null() {
            let current_ref = unsafe { &mut *current };
            let current_addr = current as usize;

            // حساب المحاذاة المطلوبة
            let aligned_start = align_up(current_addr + core::mem::size_of::<usize>(), align);
            let alloc_start = aligned_start - core::mem::size_of::<usize>();
            let padding = alloc_start - current_addr;
            let needed = padding + core::mem::size_of::<usize>() + size;

            if current_ref.size >= needed {
                let remaining = current_ref.size - needed;
                let next = current_ref.next;

                if remaining >= MIN_BLOCK_SIZE {
                    // تقسيم: الجزء المتبقي يصبح كتلة حرة جديدة
                    let new_node_addr = current_addr + needed;
                    let new_node = new_node_addr as *mut FreeNode;
                    unsafe {
                        (*new_node).size = remaining;
                        (*new_node).next = next;
                    }

                    if prev.is_null() {
                        self.head = new_node;
                    } else {
                        unsafe { (*prev).next = new_node; }
                    }
                } else {
                    // الكتلة كلها تُستهلك
                    if prev.is_null() {
                        self.head = next;
                    } else {
                        unsafe { (*prev).next = next; }
                    }
                }

                // كتابة حجم الكتلة قبل المؤشر المرجع (لاستخدامه عند dealloc)
                let size_ptr = alloc_start as *mut usize;
                unsafe { *size_ptr = needed; }

                return (alloc_start + core::mem::size_of::<usize>()) as *mut u8;
            }

            prev = current;
            current = current_ref.next;
        }

        ptr::null_mut() // لا توجد كتلة كافية
    }

    /// تحرير كتلة مع دمج الجيران (Coalescing)
    ///
    /// الدمج يمنع التفتت: لو حررت كتلتين متجاورتين، تندمج لكتلة أكبر
    /// بدل ما تبقى كتلتين صغيرتين لا تكفيان لتخصيص كبير
    unsafe fn dealloc_inner(&mut self, ptr: *mut u8, _layout: Layout) {
        if ptr.is_null() { return; }

        // قراءة الحجم المخزن قبل المؤشر
        let size_ptr = (ptr as usize - core::mem::size_of::<usize>()) as *mut usize;
        let block_addr = size_ptr as usize - (size_ptr as usize - (ptr as usize - core::mem::size_of::<usize>()));
        let block_size = *size_ptr;
        let block_start = size_ptr as usize;

        // إدراج الكتلة في القائمة مرتبة حسب العنوان (للتسهيل على الدمج)
        let new_node = block_start as *mut FreeNode;
        (*new_node).size = block_size;

        // البحث عن الموقع الصحيح في القائمة المرتبة
        let mut prev: *mut FreeNode = ptr::null_mut();
        let mut current = self.head;

        while !current.is_null() && (current as usize) < block_start {
            prev = current;
            current = (*current).next;
        }

        (*new_node).next = current;

        if prev.is_null() {
            self.head = new_node;
        } else {
            (*prev).next = new_node;
        }

        // ── الدمج (Coalescing) ──────────────────────────────
        // محاولة دمج الكتلة الجديدة مع الكتلة التالية
        if !(*new_node).next.is_null() {
            let next = (*new_node).next;
            let new_node_end = new_node as usize + (*new_node).size;
            if new_node_end == next as usize {
                // متجاورتان! ندمجهما
                (*new_node).size += (*next).size;
                (*new_node).next = (*next).next;
            }
        }

        // محاولة دمج الكتلة السابقة مع الكتلة الجديدة
        if !prev.is_null() {
            let prev_end = prev as usize + (*prev).size;
            if prev_end == new_node as usize {
                // متجاورتان! ندمجهما
                (*prev).size += (*new_node).size;
                (*prev).next = (*new_node).next;
            }
        }
    }
}

// ── المحاذاة ─────────────────────────────────────────────────────

fn align_up(addr: usize, align: usize) -> usize {
    (addr + align - 1) & !(align - 1)
}

// ── المخصص العام (GlobalAlloc) ─────────────────────────────────────

/// غلاف آمن حول المخصص — محمي بـ Mutex + تعطيل المقاطعات
pub struct LockedAllocator {
    inner: Mutex<LinkedListAllocator>,
}

impl LockedAllocator {
    pub const fn new() -> Self {
        LockedAllocator {
            inner: Mutex::new(LinkedListAllocator::new()),
        }
    }
}

/// تعطيل المقاطعات واستعادتها — حماية من reentrancy
///
/// 🔴 لماذا هذا ضروري؟
/// لو المقاطعات شغالة ومعالج مقاطعة حاول يخصص ذاكرة أثناء
/// ما الكود الرئيسي يعدّل القائمة المترابطة → فساد بنية البيانات
unsafe fn interrupts_disable() -> bool {
    let flags: u64;
    core::arch::asm!("pushfq; pop {}", out(reg) flags);
    let were_enabled = (flags >> 9) & 1 == 1; // bit 9 = IF
    core::arch::asm!("cli", options(nostack, preserves_flags));
    were_enabled
}

unsafe fn interrupts_restore(were_enabled: bool) {
    if were_enabled {
        core::arch::asm!("sti", options(nostack, preserves_flags));
    }
}

unsafe impl GlobalAlloc for LockedAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let were_enabled = interrupts_disable();
        let result = self.inner.lock().alloc_inner(layout);
        interrupts_restore(were_enabled);
        result
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        let were_enabled = interrupts_disable();
        self.inner.lock().dealloc_inner(ptr, layout);
        interrupts_restore(were_enabled);
    }
}

// ── المخصص العام ──────────────────────────────────────────────────

#[global_allocator]
static ALLOCATOR: LockedAllocator = LockedAllocator::new();

// ── تهيئة الكومة ──────────────────────────────────────────────────

/// تهيئة الكومة: تخصيص إطارات فيزيائية، ربطها بالعناوين الافتراضية،
/// وتهيئة المخصص
///
/// # التصميم القابل للتوسعة
/// لتوسيع الكومة لاحقاً، استدعِ هذه الدالة مرة أخرى بحجم أكبر
/// أو أنشئ دالة `expand_heap()` تضيف صفحات إضافية
pub unsafe fn init_heap() -> Result<(), &'static str> {
    let pages = HEAP_INITIAL_SIZE / vmm::PAGE_SIZE;

    // ربط كل صفحة من الكومة
    for i in 0..pages {
        let virt = HEAP_START + (i * vmm::PAGE_SIZE) as u64;
        let phys = super::alloc_frame().ok_or("Heap: out of physical memory")?;
        vmm::map_page(virt, phys, vmm::PTE_WRITABLE)?;
    }

    // تهيئة المخصص
    ALLOCATOR.inner.lock().init(HEAP_START as usize, HEAP_INITIAL_SIZE);

    Ok(())
}
