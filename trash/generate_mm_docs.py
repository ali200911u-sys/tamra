import os

DOCS_DIR = "docs/src/docs/structure/kernel/mm"

def write_doc(path, content):
    full_path = os.path.join(DOCS_DIR, path)
    os.makedirs(os.path.dirname(full_path), exist_ok=True)
    with open(full_path, "w", encoding="utf-8") as f:
        f.write(content)

# 1. mm/mod.rs (Physical Memory Manager)
mm_mod_rs = """# 🗄️ مدير الذاكرة الفيزيائية `mm/mod.rs` (PMM)

مرحباً بك في مدير الذاكرة الفيزيائية (Physical Memory Manager). هذا الملف هو "المحاسب" الذي يعرف أين توجد كل بايت في شريحة الـ RAM الخاصة بك، وما إذا كانت متاحة للاستخدام أم لا.

## 1. كيف يعرف النواة حجم الـ RAM المتاح؟
عندما تقلع حاسبة x86، فإن الـ RAM لا تكون كلها متاحة للنواة! هناك أجزاء محجوزة للـ BIOS، وأجزاء لبطاقة الشاشة، وأجزاء محجوزة للعتاد.
لكي نعرف الذاكرة المتاحة فعلياً، نعتمد على محمل الإقلاع (GRUB) الذي يترك لنا "خريطة" تسمى **Multiboot2 Memory Map** في الذاكرة.

```rust
// نقرأ الخريطة التي تركها لنا GRUB
let mb2_info = &*(mb2_ptr as *const Mb2Info);
// ...
if entry.entry_type == 1 { // رقم 1 يعني RAM متاح للاستخدام (Available)
    let start = (entry.base_addr as usize + PAGE_SIZE - 1) / PAGE_SIZE;
    let end   = (entry.base_addr + entry.length) as usize / PAGE_SIZE;
    for frame in start..end.min(MAX_PAGES) {
        mark_free(frame); // نبلغ المحاسب أن هذا الإطار متاح!
    }
}
```

## 2. تقنية الـ Bitmap Allocator
لكي نتذكر أي صفحة في الـ RAM مستخدمة وأيها فارغة، نستخدم تقنية سريعة جداً تُسمى **Bitmap**.
الـ RAM تُقسم إلى "إطارات" (Frames) حجم كل منها `4KB`.
بدلاً من بناء مصفوفة معقدة، نستخدم `Bits` (أصفار ووحايد):
- `0` = الإطار متاح (Free).
- `1` = الإطار محجوز (Used).

```rust
const MAX_PAGES: usize = 32768;  // ندعم حتى 128MB من الـ RAM
const BITMAP_SIZE: usize = MAX_PAGES / 64; // نحتاج 512 عنصر فقط من نوع u64!

static BITMAP: [AtomicU64; BITMAP_SIZE] = [ZERO; BITMAP_SIZE];
```
> 💡 **السر الهندسي:** بفضل الـ Bitmap، استطعنا إدارة `128MB` من الذاكرة باستخدام مصفوفة حجمها `4KB` فقط! هذا يعني أن مدير الذاكرة الفيزيائية الخاص بنا لا يستهلك تقريباً أي شيء من الـ RAM لكي يعمل.

## 3. حجز الذاكرة `alloc_frame`
عندما يطلب النظام ذاكرة جديدة، نقوم بالبحث السريع داخل الـ Bitmap عن أول `0` نجده:
```rust
pub fn alloc_frame() -> Option<u64> {
    for (idx, entry) in BITMAP.iter().enumerate() {
        let bits = entry.load(Ordering::Relaxed);
        if bits == u64::MAX { continue; } // جميع الإطارات الـ 64 محجوزة هنا

        let free_bit = bits.trailing_ones() as usize; // نجد أول بت متاح بسرعة البرق عتادياً!
        // ... حجز البت وإرجاع عنوان الإطار
        return Some((frame * PAGE_SIZE) as u64);
    }
    None
}
```
"""

# 2. mm/vmm.rs (Virtual Memory Manager)
mm_vmm_rs = """# 🧠 مدير الذاكرة الافتراضية `mm/vmm.rs` (VMM)

هذا هو أذكى وأعقد ملف في النواة! الـ VMM هو الجدار الأمني الفولاذي الذي يمنع البرامج من اختراق بعضها البعض أو تدمير النواة. بفضله، كل برنامج يظن أنه يمتلك الـ RAM بالكامل لنفسه!

## 1. شجرة الصفحات (4-Level Paging)
في معمارية x86_64، لا يستطيع البرنامج الوصول للـ RAM الفيزيائي مباشرة. كل عنوان يستخدمه البرنامج هو عنوان "وهمي" (Virtual).
يقوم المعالج (وحدة MMU) بترجمة العنوان الوهمي إلى حقيقي عن طريق المشي في 4 جداول متتالية (PML4 → PDP → PD → PT).

وظيفة `vmm.rs` هي إنشاء وتحديث هذه الجداول:
```rust
pub unsafe fn map_page(virt: u64, phys: u64, flags: u64) -> Result<(), &'static str> {
    let pml4_phys = read_cr3();

    // 1. نتأكد من وجود جدول المستوى الأول
    let pdp_phys = ensure_table(pml4_phys, pml4_index(virt), intermediate_flags)?;
    
    // 2. الثاني
    let pd_phys = ensure_table(pdp_phys, pdp_index(virt), intermediate_flags)?;
    
    // 3. الثالث
    let pt_phys = ensure_table(pd_phys, pd_index(virt), intermediate_flags)?;

    // 4. أخيراً، نربط العنوان الوهمي بالفعلي في الجدول الأخير
    let pt = pt_phys as *mut u64;
    pt.add(pt_index(virt)).write_volatile((phys & ADDR_MASK) | flags | PTE_PRESENT);
}
```
بدون `map_page`، أي محاولة للوصول إلى متغير ستؤدي إلى شاشة الموت (Page Fault)!

## 2. السر الأمني: فضاء عناوين مستقل لكل برنامج
السبب الذي يجعل نظام "دجلة" آمناً هو الدالة السحرية `create_user_address_space`.
عندما نشغل برنامجاً جديداً (مثل `init`)، لا نضعه في نفس جدول الذاكرة مع النواة. بل نبني له جدول `PML4` جديد كلياً!

```rust
pub unsafe fn create_user_address_space() -> Result<u64, &'static str> {
    // 1. نخصص جدول رئيسي جديد للبرنامج
    let new_pml4_phys = super::alloc_frame().unwrap();
    zero_frame(new_pml4_phys);

    // 2. نقوم باستنساخ "خريطة النواة" فقط (كي يتمكن البرنامج من نداء النواة)
    // لكننا لا ننسخ ذاكرة البرامج الأخرى!
    new_pdp.add(0).write_volatile(boot_pdp.add(0).read_volatile());
    
    Ok(new_pml4_phys) // نرجع العنوان الجديد ليتم وضعه في مسجل CR3
}
```
> 🛡️ **العزل (Isolation):** بفضل هذه الدالة، كل خادم في وضع المستخدم (Ring 3) يمتلك مسجل `CR3` خاص به. إذا حاول `vfs_server` قراءة مصفوفة تخص `display_server`، فإنه سيقرأ من ذاكرة غير موجودة في جدوله وسيقوم المعالج بقتله فوراً (Page Fault) لحماية النظام!
"""

# 3. mm/heap.rs (Heap Allocator)
mm_heap_rs = """# 📦 مدير الحجز الديناميكي `mm/heap.rs`

في لغة Rust، إذا أردت استخدام `String` أو `Vec` أو `Box`، فأنت تحتاج إلى "الـ Heap".
في أنظمة التشغيل العادية (Windows/Linux)، لغة Rust تطلب الذاكرة الديناميكية من نظام التشغيل.
ولكن... **نحن نظام التشغيل!** لمن نطلب؟ يجب أن نبرمج الـ Allocator بأنفسنا!

## 1. ربط واجهة GlobalAlloc
لإخبار مترجم Rust أننا سندير الـ Heap بأنفسنا، يجب أن نُعرف كائناً يحقق واجهة `GlobalAlloc`:

```rust
#[global_allocator]
static ALLOCATOR: Spinlock<HeapAllocator> = Spinlock::new(HeapAllocator::empty());

unsafe impl GlobalAlloc for Spinlock<HeapAllocator> {
    unsafe fn alloc(&self, layout: core::alloc::Layout) -> *mut u8 {
        self.lock().allocate(layout).unwrap_or(core::ptr::null_mut())
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: core::alloc::Layout) {
        self.lock().deallocate(ptr, layout);
    }
}
```
عندما تقوم بكتابة `Box::new(5)` في كود النواة، سيتم استدعاء الدالة `alloc` المكتوبة أعلاه أوتوماتيكياً!

## 2. خوارزمية الحجز (كيف يعمل من الداخل؟)
مدير الـ Heap الخاص بنا بسيط وفعال. النواة تقوم بحجز مساحة أولية (مثلاً 1MB للـ Heap).
- عندما تطلب `Box` مساحة 32 بايت، يبحث الـ Allocator عن مساحة فارغة مستمرة.
- إذا لم يجد مساحة كافية، يمكن للنظام أن يتوسع عن طريق طلب صفحات جديدة `4KB` من الـ `vmm::map_page` (Virtual Memory) و `pmm::alloc_frame` (Physical Memory) وضمها للـ Heap.

> ⚠️ **استخدام حصري للنواة:** الـ Heap المعرف هنا هو **للنواة فقط (Ring 0)**. البرامج التي تعمل في وضع المستخدم (مثل `init` و `vfs_server`) لا تستخدم هذا الـ Heap، بل تمتلك مدير Heap منفصل خاص بها تماماً لضمان عدم استهلاك الذاكرة المخصصة للنواة!
"""

write_doc("mod.rs.md", mm_mod_rs)
write_doc("vmm.rs.md", mm_vmm_rs)
write_doc("heap.rs.md", mm_heap_rs)

