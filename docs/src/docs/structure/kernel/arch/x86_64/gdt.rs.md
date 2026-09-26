# 🛡️ جدول الواصفات العام `arch/x86_64/gdt.rs`

الـ GDT (Global Descriptor Table) هو نظام الحماية الأساسي في معمارية x86. وظيفته في نظام QOS هي **تقسيم الذاكرة إلى مناطق آمنة ومناطق خطرة**.

## كيف يعمل؟
في النظام، لدينا `Ring 0` وهو مخصص للنواة (له كل الصلاحيات)، و `Ring 3` المخصص لبرامج المستخدمين (محدود الصلاحيات).
لكي ننتقل من النواة إلى المستخدم، المعالج يحتاج لمعرفة أين تبدأ الذاكرة الخاصة بالمستخدم؟ هذه المعلومات تُسجل في الـ GDT.

## ترتيب الواصفات السري (Sysret)
```rust
lazy_static! {
    static ref GDT: GlobalDescriptorTable = {
        let mut gdt = GlobalDescriptorTable::new();
        let code_sel = gdt.add_entry(Descriptor::kernel_code_segment()); // الفهرس 1
        let data_sel = gdt.add_entry(Descriptor::kernel_data_segment()); // الفهرس 2
        
        let user_data_sel = gdt.add_entry(Descriptor::user_data_segment()); // الفهرس 3
        let user_code_sel = gdt.add_entry(Descriptor::user_code_segment()); // الفهرس 4
        // ... TSS
        gdt
    };
}
```
> **لماذا هذا الترتيب تحديداً؟** تعليمات العودة من مقاطعات النظام `sysret` تقوم بحساب رياضي سريع لتحديد الذاكرة بدل البحث عنها! تشترط هذه التعليمة عتادياً أن يكون واصف بيانات المستخدم `user_data` يسبق واصف كود المستخدم `user_code` مباشرة.

## مقطع المهمة `TSS`
```rust
let mut tss = TaskStateSegment::new();
tss.privilege_stack_table[0] = VirtAddr::new(0); // مكدس النواة (يُحدث مع كل Context Switch)
```
الـ TSS هو المكان الذي ينظر إليه المعالج عند حدوث مقاطعة أثناء عمل برنامج في Ring 3. يقول للمعالج: "عندما تترك برنامج المستخدم، استعمل هذا المكدس (Stack) الخاص بالنواة لكي لا يخترقك المستخدم!"
