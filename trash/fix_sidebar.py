import os

with open("docs/.vitepress/config.mjs", "r", encoding="utf-8") as f:
    config = f.read()

# Put back the kernel's textual documentation
config = config.replace(
    "{ text: '📂 التوثيق النصي الشامل', link: '/docs/folders_documentation' }",
    "{ text: '📂 التوثيق النصي للمجلدات', link: '/docs/qos-kernel/folders_documentation' }"
)

# Add the comprehensive textual documentation to the root sidebar ('/')
config = config.replace(
    "{ text: '📁 هيكل المشروع الكامل', link: '/docs/structure/' },",
    "{ text: '📁 هيكل المشروع الكامل', link: '/docs/structure/' },\n            { text: '📂 التوثيق النصي الشامل', link: '/docs/folders_documentation' },"
)

with open("docs/.vitepress/config.mjs", "w", encoding="utf-8") as f:
    f.write(config)
