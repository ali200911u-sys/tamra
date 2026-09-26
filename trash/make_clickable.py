import re

with open("docs/src/docs/nawah/folders_documentation.md", "r", encoding="utf-8") as f:
    content = f.read()

# Pattern matches: <li><strong><code>filename.rs</code></strong>
# or similar, we'll use a regex to be flexible.
# We want to replace <li><strong><code>([^<]+)</code></strong>
# with <li><a href="/docs/nawah/folders_documentation/\1"><strong><code>\1</code></strong></a>

pattern = re.compile(r'<li><strong><code>([^<]+)</code></strong>')
replacement = r'<li><a href="/docs/nawah/folders_documentation/\1"><strong><code>\1</code></strong></a>'

new_content = pattern.sub(replacement, content)

# But wait! For pic.rs / pit.rs:
# <li><strong><code>pic.rs</code> / <code>pit.rs</code></strong>
# It would be better to do it carefully.
