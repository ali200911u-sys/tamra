import os
import glob

# 1. Rename directories if they exist as UOS
dirs_to_rename = {
    "docs/src/docs/uos-kernel": "docs/src/docs/qos-kernel",
    "docs/src/docs/uos-milestones": "docs/src/docs/qos-milestones",
    "docs/src/docs/nawah": "docs/src/docs/qos-kernel",
    "docs/src/docs/dijlah-milestones": "docs/src/docs/qos-milestones"
}

for old, new in dirs_to_rename.items():
    if os.path.exists(old):
        os.rename(old, new)
        print(f"Renamed {old} -> {new}")

# 2. Text replacements
replacements = {
    "UOS": "QOS",
    "uos": "qos",
    "Dijlah OS": "QOS",
    "Dijlah-OS": "QOS",
    "Dijlah": "QOS",
    "dijlah-milestones": "qos-milestones",
    "dijlah": "qos",
    "دجلة": "QOS",
    "Nawah": "QOS Kernel",
    "/nawah/": "/qos-kernel/",
    "nawah": "qos-kernel",
    "نواة QOS Kernel": "نواة QOS",
    "نظام QOS OS": "نظام QOS",
    "qos_api": "qos-kernel_api", # Wait, nawah_api was changed to uos-kernel_api? Let's just fix the api name
}

# The previous script changed nawah_api to uos-kernel_api, which is ugly. Let's fix it to qos_api.
fix_api = {
    "uos-kernel_api": "qos_api",
    "qos-kernel_api": "qos_api",
    "nawah_api": "qos_api"
}

extensions = ["*.md", "*.mjs", "*.vue", "*.json"]
files = []
for ext in extensions:
    files.extend(glob.glob(f"docs/**/{ext}", recursive=True))

for filepath in files:
    with open(filepath, "r", encoding="utf-8") as f:
        content = f.read()
    
    new_content = content
    for old, new in replacements.items():
        new_content = new_content.replace(old, new)
    for old, new in fix_api.items():
        new_content = new_content.replace(old, new)
        
    if new_content != content:
        with open(filepath, "w", encoding="utf-8") as f:
            f.write(new_content)
        print(f"Updated {filepath}")

# Update config.mjs specifically for logo
with open("docs/.vitepress/config.mjs", "r", encoding="utf-8") as f:
    config = f.read()

config = config.replace("siteTitle: 'QOS',", "siteTitle: 'QOS',\n    logo: '/qos-logo.png',")
config = config.replace("logo: '/uos-logo.png'", "logo: '/qos-logo.png'")
# Just in case the previous siteTitle wasn't replaced properly
config = config.replace("siteTitle: '🌊 Dijlah OS'", "siteTitle: 'QOS',\n    logo: '/qos-logo.png'")

with open("docs/.vitepress/config.mjs", "w", encoding="utf-8") as f:
    f.write(config)

