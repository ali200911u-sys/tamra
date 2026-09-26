# 🔌 طبقة التجريد العتادي `hal/mod.rs`

مجلد الـ `HAL` (Hardware Abstraction Layer) هو الجدار الفاصل بين "منطق النواة" و "العتاد الفعلي". النواة لا يجب أبداً أن تعرف ما هو الـ VGA أو الـ Serial Port، بل يجب أن تعرف فقط أن هناك شيئاً يمكنه **طباعة النصوص**.

## لماذا نستخدم الـ HAL؟
إذا أردنا غداً تغيير النظام ليعمل على معمارية ARM أو Raspberry Pi بدلاً من x86، فلن نضطر لتعديل كود النواة الأساسي في `core`! سنقوم فقط بإعادة كتابة تطبيقات الـ HAL للعتاد الجديد.

## الواجهة `TextOutput`
```rust
pub enum Color {
    Black = 0, Blue, Green, Cyan, Red, Magenta, Brown, LightGray,
    DarkGray, LightBlue, LightGreen, LightCyan, LightRed, Pink, Yellow, White,
}

pub trait TextOutput {
    fn write_char(&mut self, c: u8);
    fn write_str(&mut self, s: &str);
    fn write_colored(&mut self, s: &str, fg: Color, bg: Color);
    fn clear(&mut self);
}
```
هنا، نحن نُعرّف "عقداً" (Trait) يُلزم أي معمارية (مثلاً `arch/x86_64`) بأن توفر شاشة قادرة على تنفيذ هذه الدوال. 

الآن، كود النواة الرئيسي يستخدم `TextOutput` فقط دون أن يعرف كيف تُطبع الأحرف فعلياً في الشاشة!
