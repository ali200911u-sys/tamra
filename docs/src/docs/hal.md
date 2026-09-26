# طبقة التجريد (HAL)

## المشكلة التي يحلها HAL

في معظم أنظمة التشغيل، يتكلم الـ kernel مع VGA مباشرة:
```rust
// ❌ هذا ما نتجنبه
let vga = 0xb8000 as *mut u8;
unsafe { *vga = b'A'; }
```

هذا الكود **مربوط** بـ x86_64 وبـ VGA Text Mode. لو أردنا دعم ARM64 لاحقاً؟ نعدّل كل مكان.

## الحل: عقود (Traits) مستقلة

في `kernel/hal/mod.rs`، نعرّف ما يحتاجه الـ kernel **بدون تفاصيل تنفيذ**:

```rust
pub enum Color {
    Black, Red, Green, Yellow, Blue,
    Magenta, Cyan, White, DarkGray,
    LightRed, LightGreen, LightYellow,
    LightBlue, LightMagenta, LightCyan, LightGray,
}

pub trait TextOutput {
    fn write_str(&mut self, s: &str);
    fn write_colored(&mut self, s: &str, fg: Color, bg: Color);
    fn clear(&mut self);
}
```

## التطبيق لـ x86_64

في `kernel/arch/x86_64/vga_output.rs`:

```rust
pub struct VgaTextOutput;

impl TextOutput for VgaTextOutput {
    fn write_colored(&mut self, s: &str, fg: HalColor, bg: HalColor) {
        vga::WRITER.lock().write_colored_raw(s, map_color(fg), map_color(bg));
    }
    // ...
}

fn map_color(c: HalColor) -> vga::Color {
    match c {
        HalColor::Yellow => vga::Color::Brown,  // VGA لا يعرف "Yellow" حقيقية
        HalColor::White  => vga::Color::White,
        // ...
    }
}
```

::: tip الفائدة المستقبلية
لإضافة دعم ARM64، نكتب `kernel/arch/arm64/uart_output.rs` يطبّق نفس `TextOutput` trait — ولا نلمس `kernel/core/` أبداً.
:::

## لماذا `enum Color` وليس `u8`؟

استخدام `u8` الخام يُسرّب تفاصيل VGA إلى الـ HAL. مثلاً:
- VGA يعتبر `6` = `Brown`، لكن الـ HAL يُسمّيه `Yellow`
- ARM UART لا يفهم ألوان VGA أصلاً

بتعريف `enum Color` في الـ HAL، كل معمارية تترجم الألوان كما تشاء.
