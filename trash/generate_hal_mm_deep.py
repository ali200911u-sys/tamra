import os

def write_doc(path, content):
    full_path = os.path.join("docs/src/docs/nawah/folders_documentation", path)
    os.makedirs(os.path.dirname(full_path), exist_ok=True)
    with open(full_path, "w", encoding="utf-8") as f:
        f.write(content)

# 1. hal/mod.rs
hal_md = """# 🛡️ الدرع التجريدي: تشريح `hal/mod.rs`

في عالم أنظمة التشغيل، أكبر خطأ يمكن أن ترتكبه هو أن تجعل "النواة" تعتمد على قطعة عتاد محددة. 
ماذا لو أردنا نقل نظام "دجلة" من معالجات الحواسيب (x86_64) إلى معالجات الهواتف الذكية (ARM)؟ لو كانت النواة تكتب في شاشة الـ VGA مباشرة، فسنضطر لإعادة كتابة النواة بالكامل!

هنا يأتي دور طبقة التجريد العتادي (Hardware Abstraction Layer - HAL).

## عقد الالتزام (The Trait Contract)
بدلاً من أن تقوم النواة بالطباعة المباشرة، هي تعلن عن "شروط" يجب أن يلتزم بها أي عتاد يريد العمل معها. في لغة Rust، نستخدم واجهات (Traits) لكتابة هذه العقود:

```rust
pub trait TextOutput {
    fn write_char(&mut self, c: u8);
    fn write_str(&mut self, s: &str) {
        for b in s.bytes() {
            self.write_char(b);
        }
    }
    // ... دوال تغيير الألوان ...
}
```

## كيف تستفيد النواة من هذا الدرع؟
بفضل هذا الكود، النواة في ملف `lib.rs` لم تعد تهتم بنوع الشاشة، ولا بعنوان الذاكرة، ولا بأي تعقيد فيزيائي. هي تستخدم هذا العقد فقط:

```rust
// النواة تطلب من المعمارية أياً كانت إعطاءها كائن يحقق عقد TextOutput
let mut out = arch::x86_64::VgaTextOutput; 

// النواة تستخدم الدالة بأناقة، والـ HAL يقرر كيف تُطبع فعلياً!
out.write_colored(">>> Booting Nawah Microkernel... <<<\n", Color::LightGreen, Color::Black);
```

### 🎯 الخلاصة
ملف `hal/mod.rs` هو العقل الدبلوماسي للنظام. هو يحمي كود النواة (العبقري والمستقل) من التلوث بتفاصيل العتاد (المزعجة والمتغيرة).
"""

# 2. mm/mod.rs
mm_mod_md = """# 🗄️ المحاسب الأكبر: تشريح `mm/mod.rs` (الذاكرة الفيزيائية)

مرحباً بك في إدارة الذاكرة الفيزيائية (PMM). هذا الملف وظيفته الإجابة على سؤال واحد فقط: "هل هذه الصفحة من الـ RAM متاحة أم محجوزة؟". ولكن الإجابة على هذا السؤال بسرعة فائقة تتطلب هندسة ذكية جداً.

## 1. وراثة خريطة الـ GRUB
كيف يعرف النظام حجم الـ RAM أصلاً؟ الـ BIOS هو الوحيد الذي يعرف ذلك أثناء إقلاع الجهاز، ويقوم بتسليم هذه المعلومات لمحمل الإقلاع (GRUB)، والذي بدوره يسلمنا إياها عبر `mb2_ptr`.

```rust
if tag.tag_type == 6 { // Multiboot2 Memory Map Tag
    let start = (entry.base_addr as usize + PAGE_SIZE - 1) / PAGE_SIZE;
    let end   = (entry.base_addr + entry.length) as usize / PAGE_SIZE;
    for frame in start..end.min(MAX_PAGES) {
        mark_free(frame); // الإطار متاح!
    }
}
```

## 2. عبقرية الـ Bitmap (الضغط الأقصى)
بدلاً من إنشاء مصفوفة ضخمة لتخزين حالة كل إطار (Frame) من الذاكرة (مما سيستهلك الـ RAM نفسه!)، نستخدم مصفوفة من الـ `Bits` (أصفار ووحايد):
```rust
const MAX_PAGES: usize = 32768;  // ندعم حتى 128MB
const BITMAP_SIZE: usize = MAX_PAGES / 64; // 512 عنصر u64 فقط (4 كيلوبايت!)

static BITMAP: [AtomicU64; BITMAP_SIZE] = [ZERO; BITMAP_SIZE];
```
هل تتخيل؟ نحن ندير `128,000,000` بايت باستخدام `4096` بايت فقط! كل بت يمثل صفحة بحجم 4KB (0 = فارغ، 1 = محجوز).

## 3. الحجز بسرعة البرق (Trailing Ones)
عندما يطلب النظام ذاكرة عبر `alloc_frame()`، فنحن لا نمر على الـ Bits واحداً تلو الآخر في حلقة بطيئة. نستخدم تعليمات المعالج السحرية!

```rust
let free_bit = bits.trailing_ones() as usize; 
```
هذه التعليمة العتادية تعثر على أول `0` في غضون دورة معالج واحدة (Clock Cycle)، مما يجعل مدير الذاكرة لدينا قادراً على تلبية آلاف الطلبات في أجزاء من الثانية!
"""

# 3. mm/vmm.rs
mm_vmm_md = """# 🧠 جدار العزل الفولاذي: تشريح `mm/vmm.rs` (الذاكرة الافتراضية)

هذا هو أذكى وأعقد وأهم ملف أمني في نظام دجلة! الـ VMM (Virtual Memory Manager) هو الساحر الذي يقنع كل برنامج بأنه يمتلك الـ RAM بالكامل، وهو السجان الذي يمنع البرامج من رؤية ذاكرة بعضها البعض.

## 1. المشي في الظلام (Page Walk)
كلما طلب برنامج عنواناً وهمياً (مثل `0x8000_0000`)، يجب على المعالج ترجمته لعنوان فيزيائي (حقيقي). يحدث هذا عبر الغوص في 4 مستويات من الجداول (4-Level Paging). 
دالة `map_page` وظيفتها بناء هذه الجداول:

```rust
pub unsafe fn map_page(virt: u64, phys: u64, flags: u64) -> Result<(), &'static str> {
    let pml4_phys = read_cr3(); // المستوى الرابع (الرئيسي)

    // نتأكد من وجود الجداول الفرعية، وإذا لم تكن موجودة نخلقها ونصفرها!
    let pdp_phys = ensure_table(pml4_phys, pml4_index(virt), intermediate_flags)?;
    let pd_phys = ensure_table(pdp_phys, pdp_index(virt), intermediate_flags)?;
    let pt_phys = ensure_table(pd_phys, pd_index(virt), intermediate_flags)?;

    // أخيراً: نكتب العنوان الفيزيائي في الجدول الأخير
    let pt = pt_phys as *mut u64;
    pt.add(pt_index(virt)).write_volatile((phys & ADDR_MASK) | flags | PTE_PRESENT);
    Ok(())
}
```

## 2. السر الأمني: فضاء CR3 المستقل لكل عملية
في الأنظمة الدقيقة (Microkernels)، كل خادم (كخادم الملفات) يعيش في عزلة تامة. الدالة السحرية `create_user_address_space` هي المسؤولة عن ذلك:

```rust
pub unsafe fn create_user_address_space() -> Result<u64, &'static str> {
    // 1. نخصص جدول رئيسي (PML4) جديد كلياً
    let new_pml4_phys = super::alloc_frame().unwrap();
    zero_frame(new_pml4_phys);

    // 2. نستنسخ جداول النواة فقط (لكي يستطيع البرنامج التواصل مع النواة)
    new_pdp.add(0).write_volatile(boot_pdp.add(0).read_volatile()); // 0-1GB
    new_pdp.add(1).write_volatile(boot_pdp.add(1).read_volatile()); // 1-2GB

    // 3. نعيد عنوان الجدول الجديد لكي يُحمل في المسجل CR3 عند التبديل لهذه العملية
    Ok(new_pml4_phys)
}
```
**النتيجة؟** خادم الملفات مستحيل أن يقرأ مصفوفات خادم الشاشة، لأنهما ببساطة يملكان جدولي `CR3` مختلفين، وما هو موجود عند الأول، لا وجود له في خريطة الثاني (Page Fault)!
"""

# 4. mm/heap.rs
mm_heap_md = """# 📦 صندوق الألعاب: تشريح `mm/heap.rs` (مدير الحجز الديناميكي)

في لغة Rust، العيش بدون ذاكرة ديناميكية (Dynamic Allocation) هو جحيم حقيقي! لن تستطيع استخدام `String`، ولا `Vec`، ولا `Box`. 
في الأنظمة العادية، لغة Rust تطلب الذاكرة من نظام التشغيل (عبر `malloc` في C).
ولكن هنا، **نحن نظام التشغيل!** يجب أن نبرمج مدير الـ Heap الخاص بنا لنطعم لغة Rust!

## 1. تحقيق واجهة `GlobalAlloc`
يجب أن نقوم ببناء كائن، ثم نضع فوقه وسم `#[global_allocator]` ليقوم المترجم بتوجيه جميع استدعاءات `Box` و `String` إليه تلقائياً.

```rust
#[global_allocator]
static ALLOCATOR: Spinlock<HeapAllocator> = Spinlock::new(HeapAllocator::empty());

unsafe impl GlobalAlloc for Spinlock<HeapAllocator> {
    unsafe fn alloc(&self, layout: core::alloc::Layout) -> *mut u8 {
        // عندما تكتب Box::new(5) سيتم استدعاء هذا السطر!
        self.lock().allocate(layout).unwrap_or(core::ptr::null_mut())
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: core::alloc::Layout) {
        // وعندما ينتهي عمر المتغير، يُستدعى هذا السطر لتحرير الذاكرة
        self.lock().deallocate(ptr, layout);
    }
}
```

## 2. هندسة الـ Bump Allocator (أو غيره)
الـ Heap هو ببساطة قطعة أرض ضخمة (مثلاً 1MB) نحجزها للنواة عند بدء التشغيل.
* الـ Allocator يحتفظ بمؤشر (Pointer) يدل على أول مساحة فارغة.
* كلما طُلب حجز جديد، يُحرَّك المؤشر للأمام بمقدار الحجم المطلوب.
* إذا امتلأت مساحة الـ Heap، يستعين الـ Allocator بـ الـ VMM (`map_page`) لجلب صفحات جديدة وضمها لأرض الـ Heap!

> ⚠️ **ملاحظة أمنية قوية:** الـ Heap الذي بُرمج هنا هو **للنواة فقط (Ring 0)**. البرامج التي تعمل في وضع المستخدم (Ring 3) تمتلك مدير Heap منفصل خاص بها تماماً، ولا تشارك النواة في هذا الـ Heap قط. هذا يمنع أي عملية خبيثة من استهلاك (استنفاد) ذاكرة النواة (OOM)!
"""

write_doc("hal/mod.rs.md", hal_md)
write_doc("mm/mod.rs.md", mm_mod_md)
write_doc("mm/vmm.rs.md", mm_vmm_md)
write_doc("mm/heap.rs.md", mm_heap_md)

