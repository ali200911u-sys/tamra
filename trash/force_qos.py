import glob
import os

replacements = {
    "UOS Kernel": "QOS Kernel",
    "UOS": "QOS",
    "uos": "qos",
    "دجلة": "QOS",
    "Nawah": "QOS Kernel",
    "nawah": "qos-kernel",
    "uos-kernel": "qos-kernel",
    "uos-milestones": "qos-milestones"
}

files = glob.glob("docs/**/*.md", recursive=True) + glob.glob("docs/**/*.mjs", recursive=True) + glob.glob("docs/**/*.vue", recursive=True) + glob.glob("docs/**/*.json", recursive=True)

for filepath in files:
    with open(filepath, "r", encoding="utf-8") as f:
        content = f.read()
    
    new_content = content
    for old, new in replacements.items():
        new_content = new_content.replace(old, new)
        
    if new_content != content:
        with open(filepath, "w", encoding="utf-8") as f:
            f.write(new_content)
        print(f"Fixed {filepath}")
