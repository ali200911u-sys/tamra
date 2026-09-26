with open("docs/src/docs/nawah/index.md", "r", encoding="utf-8") as f:
    lines = f.readlines()

new_section = """
    <!-- 8. Interrupts & Drivers -->
    <div class="module-box">
      <div class="module-title">⚡ المقاطعات والتعريفات (Interrupts & Drivers)</div>
      <div class="file-links-list">
        <a href="/docs/structure/kernel/interrupts/mod.rs" class="file-link-item">
          <span class="pill rs">RS</span>
          <span class="file-link-name">interrupts/mod.rs</span>
          <span class="file-link-desc">جدول IDT واصطياد أخطاء النظام (Page Faults وغيرها)</span>
        </a>
        <a href="/docs/structure/kernel/drivers/vga.rs" class="file-link-item">
          <span class="pill rs">RS</span>
          <span class="file-link-name">drivers/vga.rs</span>
          <span class="file-link-desc">التعريف القديم للشاشة (أرشيف مرحلة ما قبل الـ HAL)</span>
        </a>
      </div>
    </div>
"""

# Find the insertion point before the closing </div> of the modules-grid
for i, line in enumerate(lines):
    if "<!-- 7." in line:
        # Find the end of module 7
        for j in range(i, len(lines)):
            if "  </div>\n" == lines[j] and '</div>\n' == lines[j+1]:
                lines.insert(j+2, new_section)
                break
        break

with open("docs/src/docs/nawah/index.md", "w", encoding="utf-8") as f:
    f.writelines(lines)
