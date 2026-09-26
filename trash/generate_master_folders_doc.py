import os

with open("docs/src/docs/services/index.md", "r", encoding="utf-8") as f:
    services_content = f.read()

with open("docs/src/docs/apps/index.md", "r", encoding="utf-8") as f:
    apps_content = f.read()

# We will create a master folders_documentation.md
master_md = """# 📂 التوثيق النصي للمجلدات (النظام بالكامل)

هذا هو الفهرس الشامل لكل مجلدات ومكونات نظام QOS. من هنا يمكنك استكشاف كل قطعة من الكود وفهم فلسفتها المعمارية.

<br>

<div class="module-box" style="border-right: 5px solid #ef4444;">
  <div class="module-title">🛡️ النواة الدقيقة (qos-kernel)</div>
  <p>هذا المجلد يحتوي على النواة الأساسية، إدارة الذاكرة، المجدول، ومحمل الـ ELF.</p>
  <a href="/docs/qos-kernel/folders_documentation" class="portal-btn" style="width: fit-content;">استكشف التوثيق النصي لمجلدات النواة 👈</a>
</div>

<br>

## ⚙️ خوادم النظام (services)
"""

# Extract the module boxes from services
services_boxes = []
in_box = False
box_content = []
for line in services_content.split('\n'):
    if '<div class="module-box"' in line:
        in_box = True
        box_content.append(line.replace('style="margin-top: 1.5rem;"', 'style="border-right: 5px solid #10b981;"').replace('style="margin-top: 1.5rem; opacity: 0.7;"', 'style="border-right: 5px solid #10b981; opacity: 0.7;"'))
    elif in_box:
        box_content.append(line)
        if line.strip() == '</div>':
            in_box = False
            services_boxes.append('\n'.join(box_content))
            box_content = []

master_md += "\n<br>\n".join(services_boxes)
master_md += "\n\n<br>\n\n## 📱 تطبيقات المستخدم والواجهات (apps)\n\n"

# Extract the guide cards from apps
apps_boxes = []
in_box = False
box_content = []
for line in apps_content.split('\n'):
    if '<a class="guide-card"' in line:
        in_box = True
        # Convert it to a module-box style
        href = line.split('href="')[1].split('"')[0]
        box_content = [f'<div class="module-box" style="border-right: 5px solid #f59e0b;">',
                       f'  <ul><li><a href="{href}"><strong>']
    elif in_box:
        if '<h3>' in line:
            title = line.replace('<h3>', '').replace('</h3>', '').strip()
            box_content[-1] += f'{title}</strong></a></li></ul>'
        elif '<p>' in line:
            desc = line.replace('<p>', '').replace('</p>', '').strip()
            box_content.append(f'  <p>{desc}</p>')
        elif line.strip() == '</a>':
            in_box = False
            box_content.append('</div>')
            apps_boxes.append('\n'.join(box_content))
            box_content = []

master_md += "\n<br>\n".join(apps_boxes)

master_md += """

<style>
.module-box {
  background: var(--vp-c-bg-soft);
  border: 1px solid var(--vp-c-divider);
  border-radius: 14px;
  padding: 1.25rem;
  display: flex;
  flex-direction: column;
  gap: 0.75rem;
  margin-bottom: 1.5rem;
}
.module-title {
  font-family: 'Cairo', sans-serif;
  font-weight: 700;
  font-size: 1.05rem;
  color: var(--vp-c-text-1);
  padding-bottom: 0.5rem;
  border-bottom: 1px solid var(--vp-c-divider);
}
.portal-btn {
  font-size: 0.9rem;
  font-weight: 700;
  padding: 6px 16px;
  border-radius: 8px;
  background: var(--vp-c-brand-soft);
  color: var(--vp-c-brand-1) !important;
  border: 1px solid var(--vp-c-brand-1);
  text-decoration: none !important;
  transition: all 0.2s ease;
  display: inline-block;
  margin-top: 10px;
}
.portal-btn:hover {
  background: var(--vp-c-brand-1);
  color: #fff !important;
  transform: translateX(-2px);
}
</style>
"""

with open("docs/src/docs/folders_documentation.md", "w", encoding="utf-8") as f:
    f.write(master_md)

# Now we need to delete the boxes from services/index.md and apps/index.md
# We'll just replace services/index.md to point to the master page.
new_services_index = """# ⚙️ خوادم النظام (System Services)

أهلاً بك في فضاء المستخدم (Ring 3)! هنا تبدأ الحياة الحقيقية لنظام **QOS**.

تم نقل التوثيق النصي لمجلدات الخدمات إلى [التوثيق النصي للمجلدات](/docs/folders_documentation).
"""
with open("docs/src/docs/services/index.md", "w", encoding="utf-8") as f:
    f.write(new_services_index)

new_apps_index = """# 📱 تطبيقات المستخدم والواجهات (Apps & Shell)

دليل البرامج والواجهات التفاعلية المستقلة في نظام تشغيل QOS.

تم نقل التوثيق النصي لمجلدات التطبيقات إلى [التوثيق النصي للمجلدات](/docs/folders_documentation).
"""
with open("docs/src/docs/apps/index.md", "w", encoding="utf-8") as f:
    f.write(new_apps_index)

