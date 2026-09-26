import os
import glob

# 1. Rename directories
dirs_to_rename = {
    "docs/src/docs/nawah": "docs/src/docs/uos-kernel",
    "docs/src/docs/dijlah-milestones": "docs/src/docs/uos-milestones"
}

for old, new in dirs_to_rename.items():
    if os.path.exists(old):
        os.rename(old, new)
        print(f"Renamed {old} -> {new}")

# 2. Text replacements in all files
replacements = {
    "Dijlah OS": "UOS",
    "Dijlah-OS": "UOS",
    "Dijlah": "UOS",
    "dijlah-milestones": "uos-milestones",
    "dijlah": "uos",
    "دجلة": "UOS",
    "Nawah": "UOS Kernel",
    "/nawah/": "/uos-kernel/",
    "نواة UOS Kernel": "نواة UOS",
    "نظام UOS OS": "نظام UOS",
}

for filepath in glob.glob("docs/**/*.md", recursive=True) + glob.glob("docs/**/*.mjs", recursive=True):
    with open(filepath, "r", encoding="utf-8") as f:
        content = f.read()
    
    new_content = content
    for old, new in replacements.items():
        new_content = new_content.replace(old, new)
        
    if new_content != content:
        with open(filepath, "w", encoding="utf-8") as f:
            f.write(new_content)
        print(f"Updated {filepath}")

# Update config.mjs specifically for logo
with open("docs/.vitepress/config.mjs", "r", encoding="utf-8") as f:
    config = f.read()

if "logo:" not in config:
    config = config.replace("siteTitle: '🌊 UOS',", "siteTitle: 'UOS',\n    logo: '/uos-logo.png',")

with open("docs/.vitepress/config.mjs", "w", encoding="utf-8") as f:
    f.write(config)

