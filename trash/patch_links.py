import re

with open("docs/src/docs/nawah/folders_documentation.md", "r", encoding="utf-8") as f:
    content = f.read()

# Replace specific lines
replacements = {
    "<li><strong><code>lib.rs</code></strong>:": "<li><a href=\"/docs/nawah/folders_documentation/core/lib.rs\"><strong><code>lib.rs</code></strong></a>:",
    
    "<li><strong><code>gdt.rs</code></strong>:": "<li><a href=\"/docs/nawah/folders_documentation/arch/gdt.rs\"><strong><code>gdt.rs</code></strong></a>:",
    "<li><strong><code>pic.rs</code> / <code>pit.rs</code></strong>:": "<li><a href=\"/docs/nawah/folders_documentation/arch/pic.rs\"><strong><code>pic.rs</code></strong></a> / <a href=\"/docs/nawah/folders_documentation/arch/pit.rs\"><strong><code>pit.rs</code></strong></a>:",
    "<li><strong><code>syscall.rs</code></strong>:": "<li><a href=\"/docs/nawah/folders_documentation/arch/syscall.rs\"><strong><code>syscall.rs</code></strong></a>:",
    "<li><strong><code>percpu.rs</code></strong>:": "<li><a href=\"/docs/nawah/folders_documentation/arch/percpu.rs\"><strong><code>percpu.rs</code></strong></a>:",
    "<li><strong><code>vga_output.rs</code></strong>:": "<li><a href=\"/docs/nawah/folders_documentation/arch/vga_output.rs\"><strong><code>vga_output.rs</code></strong></a>:",
    
    "<li><strong><code>mod.rs</code></strong>: يحتوي على واجهات": "<li><a href=\"/docs/nawah/folders_documentation/hal/mod.rs\"><strong><code>mod.rs</code></strong></a>: يحتوي على واجهات",
    
    "<li><strong><code>mod.rs</code></strong>: مدير الذاكرة الفيزيائية": "<li><a href=\"/docs/nawah/folders_documentation/mm/mod.rs\"><strong><code>mod.rs</code></strong></a>: مدير الذاكرة الفيزيائية",
    "<li><strong><code>vmm.rs</code></strong>:": "<li><a href=\"/docs/nawah/folders_documentation/mm/vmm.rs\"><strong><code>vmm.rs</code></strong></a>:",
    "<li><strong><code>heap.rs</code></strong>:": "<li><a href=\"/docs/nawah/folders_documentation/mm/heap.rs\"><strong><code>heap.rs</code></strong></a>:",
    
    "<li><strong><code>mod.rs</code></strong>: المجدول الأساسي": "<li><a href=\"/docs/nawah/folders_documentation/sched/mod.rs\"><strong><code>mod.rs</code></strong></a>: المجدول الأساسي",
    "<li><strong><code>task.rs</code></strong>:": "<li><a href=\"/docs/nawah/folders_documentation/sched/task.rs\"><strong><code>task.rs</code></strong></a>:",
    "<li><strong><code>user_init.rs</code></strong>:": "<li><a href=\"/docs/nawah/folders_documentation/sched/user_init.rs\"><strong><code>user_init.rs</code></strong></a>:",
    
    "<li><strong><code>mod.rs</code></strong>: يحتوي على موزع نداءات": "<li><a href=\"/docs/nawah/folders_documentation/ipc/mod.rs\"><strong><code>mod.rs</code></strong></a>: يحتوي على موزع نداءات",
    
    "<li><strong><code>mod.rs</code></strong>: يقرأ الملفات بصيغة": "<li><a href=\"/docs/nawah/folders_documentation/elf/mod.rs\"><strong><code>mod.rs</code></strong></a>: يقرأ الملفات بصيغة",
    
    "<li><strong><code>mod.rs</code></strong>: يضبط جدول المقاطعات": "<li><a href=\"/docs/nawah/folders_documentation/interrupts/mod.rs\"><strong><code>mod.rs</code></strong></a>: يضبط جدول المقاطعات",
    
    "<li><strong><code>vga.rs</code></strong>:": "<li><a href=\"/docs/nawah/folders_documentation/drivers/vga.rs\"><strong><code>vga.rs</code></strong></a>:",
}

for old, new in replacements.items():
    content = content.replace(old, new)

# Add some custom CSS so the links look nice and don't have default ugly styling if we want, but vitepress handles it.
with open("docs/src/docs/nawah/folders_documentation.md", "w", encoding="utf-8") as f:
    f.write(content)
