import os

with open("docs/.vitepress/config.mjs", "r", encoding="utf-8") as f:
    config = f.read()

config = config.replace(
    "{ text: '📂 التوثيق النصي للمجلدات', link: '/docs/qos-kernel/folders_documentation' }",
    "{ text: '📂 التوثيق النصي الشامل', link: '/docs/folders_documentation' }"
)

with open("docs/.vitepress/config.mjs", "w", encoding="utf-8") as f:
    f.write(config)

# Update FolderCards.vue to add the new box for "التوثيق النصي للمجلدات"
with open("docs/src/components/FolderCards.vue", "r", encoding="utf-8") as f:
    cards = f.read()

new_card = """
    <!-- 0. التوثيق النصي للمجلدات -->
    <div class="main-folder-card" style="border-right: 5px solid #ec4899;">
      <div class="card-header">
        <a href="/docs/folders_documentation" class="folder-header-link" title="افتح التوثيق النصي">
          <span class="folder-emoji">📂</span>
          <div class="folder-titles">
            <h3 class="folder-name">التوثيق النصي الشامل للمشروع <span class="nav-arrow">↗</span></h3>
            <span class="folder-sub">نظرة فنية عميقة داخل الكود</span>
          </div>
        </a>
        <div class="header-actions">
          <span class="layer-tag" style="background: rgba(236, 72, 153, 0.12); color: #ec4899; border: 1px solid rgba(236, 72, 153, 0.3);">Documentation</span>
          <a href="/docs/folders_documentation" class="portal-btn" style="color: #ec4899 !important; border-color: #ec4899;">تصفح التوثيق ←</a>
        </div>
      </div>
      <p class="card-desc">
        توثيق نصي عميق (تفصيخ معماري) لكل مجلدات المشروع (النواة، الخدمات، التطبيقات)، يشرح وظيفة كل ملف سطرًا بسطر.
      </p>
    </div>
"""

# Insert it right before "1. qos-kernel/ (النواة الدقيقة)"
cards = cards.replace("<!-- 1. qos-kernel/ (النواة الدقيقة) -->", new_card + "\n    <!-- 1. qos-kernel/ (النواة الدقيقة) -->")

with open("docs/src/components/FolderCards.vue", "w", encoding="utf-8") as f:
    f.write(cards)
