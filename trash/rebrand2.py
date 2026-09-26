import glob

replacements = {
    "Dijlah OS": "UOS",
    "Dijlah-OS": "UOS",
    "Dijlah": "UOS",
    "dijlah-milestones": "uos-milestones",
    "dijlah": "uos",
    "دجلة": "UOS",
    "Nawah": "UOS Kernel",
    "nawah": "uos-kernel", # Note: this will also change /docs/nawah/ to /docs/uos-kernel/
}

for filepath in ["docs/.vitepress/config.mjs", "docs/src/index.md"]:
    with open(filepath, "r", encoding="utf-8") as f:
        content = f.read()
    
    new_content = content
    for old, new in replacements.items():
        new_content = new_content.replace(old, new)
        
    with open(filepath, "w", encoding="utf-8") as f:
        f.write(new_content)

