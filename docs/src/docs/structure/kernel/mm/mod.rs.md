# 🗄️ مدير الذاكرة الفيزيائية `mm/mod.rs` (PMM)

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
