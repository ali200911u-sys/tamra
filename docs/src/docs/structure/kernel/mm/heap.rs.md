# 📦 مدير الحجز الديناميكي `mm/heap.rs`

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
