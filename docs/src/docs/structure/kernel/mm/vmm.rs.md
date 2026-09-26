# 🧠 مدير الذاكرة الافتراضية `mm/vmm.rs` (VMM)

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
السبب الذي يجعل نظام "QOS" آمناً هو الدالة السحرية `create_user_address_space`.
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
