<template>
<div class="vscode-explorer-wrapper">
  <div class="vscode-explorer">
    <div class="explorer-header">
      <span class="explorer-title">EXPLORER</span>
      <span class="explorer-project">QOS</span>
    </div>

    <div class="explorer-tree">

      <!-- 📁 qos-kernel/ (Microkernel) -->
      <div class="tree-item folder open" @click="toggleFolder">
        <span class="indent-0"></span>
        <span class="icon-arrow">▾</span>
        <span class="icon-arrow-closed">▸</span>
        <span class="icon-folder">📁</span>
        <span class="name">qos-kernel</span>
        <span class="badge">Microkernel</span>
      </div>

      <div class="tree-children open">
        <!-- qos-kernel/boot/ -->
        <div class="tree-item folder open" @click="toggleFolder">
          <span class="indent-1"></span>
          <span class="icon-arrow">▾</span>
          <span class="icon-arrow-closed">▸</span>
          <span class="icon-folder">📁</span>
          <span class="name">boot</span>
        </div>
        <div class="tree-children open">
          <a class="tree-item file" href="/docs/structure/boot/linker.ld">
            <span class="indent-2"></span>
            <span class="icon-arrow invisible">▸</span>
            <span class="icon-file ld">LD</span>
            <span class="name">linker.ld</span>
          </a>
          <div class="tree-item folder open" @click="toggleFolder">
            <span class="indent-2"></span>
            <span class="icon-arrow">▾</span>
            <span class="icon-arrow-closed">▸</span>
            <span class="icon-folder">📁</span>
            <span class="name">x86_64</span>
          </div>
          <div class="tree-children open">
            <a class="tree-item file" href="/docs/structure/boot/x86_64/multiboot_header.asm">
              <span class="indent-3"></span>
              <span class="icon-arrow invisible">▸</span>
              <span class="icon-file asm">ASM</span>
              <span class="name">multiboot_header.asm</span>
            </a>
            <a class="tree-item file" href="/docs/structure/boot/x86_64/start.asm">
              <span class="indent-3"></span>
              <span class="icon-arrow invisible">▸</span>
              <span class="icon-file asm">ASM</span>
              <span class="name">start.asm</span>
            </a>
            <a class="tree-item file" href="/docs/structure/boot/x86_64/long_mode_start.asm">
              <span class="indent-3"></span>
              <span class="icon-arrow invisible">▸</span>
              <span class="icon-file asm">ASM</span>
              <span class="name">long_mode_start.asm</span>
            </a>
            <a class="tree-item file" href="/docs/structure/boot/x86_64/syscall_entry.asm">
              <span class="indent-3"></span>
              <span class="icon-arrow invisible">▸</span>
              <span class="icon-file asm">ASM</span>
              <span class="name">syscall_entry.asm</span>
              <span class="badge">Ring 3</span>
            </a>
            <a class="tree-item file" href="/docs/structure/boot/x86_64/context_switch.asm">
              <span class="indent-3"></span>
              <span class="icon-arrow invisible">▸</span>
              <span class="icon-file asm">ASM</span>
              <span class="name">context_switch.asm</span>
              <span class="badge">Scheduler</span>
            </a>
          </div>
        </div>

        <!-- qos-kernel/kernel/ -->
        <div class="tree-item folder open" @click="toggleFolder">
          <span class="indent-1"></span>
          <span class="icon-arrow">▾</span>
          <span class="icon-arrow-closed">▸</span>
          <span class="icon-folder">📁</span>
          <span class="name">kernel</span>
        </div>
        <div class="tree-children open">
          <!-- kernel/arch/ -->
          <div class="tree-item folder closed" @click="toggleFolder">
            <span class="indent-2"></span>
            <span class="icon-arrow">▾</span>
            <span class="icon-arrow-closed">▸</span>
            <span class="icon-folder">📁</span>
            <span class="name">arch</span>
            <span class="badge">x86_64</span>
          </div>
          <div class="tree-children closed">
            <a class="tree-item file" href="/docs/structure/kernel/arch/x86_64/mod.rs">
              <span class="indent-3"></span>
              <span class="icon-arrow invisible">▸</span>
              <span class="icon-file rs">RS</span>
              <span class="name">mod.rs</span>
            </a>
            <a class="tree-item file" href="/docs/structure/kernel/arch/x86_64/gdt.rs">
              <span class="indent-3"></span>
              <span class="icon-arrow invisible">▸</span>
              <span class="icon-file rs">RS</span>
              <span class="name">gdt.rs</span>
              <span class="desc">GDT + TSS</span>
            </a>
            <a class="tree-item file" href="/docs/structure/kernel/arch/x86_64/syscall.rs">
              <span class="indent-3"></span>
              <span class="icon-arrow invisible">▸</span>
              <span class="icon-file rs">RS</span>
              <span class="name">syscall.rs</span>
              <span class="desc">MSRs + SCE + NXE</span>
            </a>
            <a class="tree-item file" href="/docs/structure/kernel/arch/x86_64/vga_output.rs">
              <span class="indent-3"></span>
              <span class="icon-arrow invisible">▸</span>
              <span class="icon-file rs">RS</span>
              <span class="name">vga_output.rs</span>
            </a>
          </div>

          <!-- kernel/mm/ -->
          <div class="tree-item folder closed" @click="toggleFolder">
            <span class="indent-2"></span>
            <span class="icon-arrow">▾</span>
            <span class="icon-arrow-closed">▸</span>
            <span class="icon-folder">📁</span>
            <span class="name">mm</span>
            <span class="badge">Memory</span>
          </div>
          <div class="tree-children closed">
            <a class="tree-item file" href="/docs/structure/kernel/mm/mod.rs">
              <span class="indent-3"></span>
              <span class="icon-arrow invisible">▸</span>
              <span class="icon-file rs">RS</span>
              <span class="name">mod.rs</span>
              <span class="desc">PMM & Bitmap</span>
            </a>
            <a class="tree-item file" href="/docs/structure/kernel/mm/vmm.rs">
              <span class="indent-3"></span>
              <span class="icon-arrow invisible">▸</span>
              <span class="icon-file rs">RS</span>
              <span class="name">vmm.rs</span>
              <span class="desc">4-Level Paging + CR3</span>
            </a>
          </div>

          <!-- kernel/sched/ -->
          <div class="tree-item folder closed" @click="toggleFolder">
            <span class="indent-2"></span>
            <span class="icon-arrow">▾</span>
            <span class="icon-arrow-closed">▸</span>
            <span class="icon-folder">📁</span>
            <span class="name">sched</span>
            <span class="badge">Tasks</span>
          </div>
          <div class="tree-children closed">
            <a class="tree-item file" href="/docs/structure/kernel/sched/mod.rs">
              <span class="indent-3"></span>
              <span class="icon-arrow invisible">▸</span>
              <span class="icon-file rs">RS</span>
              <span class="name">mod.rs</span>
              <span class="desc">Round-Robin & Spawn</span>
            </a>
            <a class="tree-item file" href="/docs/structure/kernel/sched/task.rs">
              <span class="indent-3"></span>
              <span class="icon-arrow invisible">▸</span>
              <span class="icon-file rs">RS</span>
              <span class="name">task.rs</span>
              <span class="desc">Task & Ports</span>
            </a>
          </div>

          <!-- kernel/ipc/ -->
          <div class="tree-item folder closed" @click="toggleFolder">
            <span class="indent-2"></span>
            <span class="icon-arrow">▾</span>
            <span class="icon-arrow-closed">▸</span>
            <span class="icon-folder">📁</span>
            <span class="name">ipc</span>
            <span class="badge">Capability</span>
          </div>
          <div class="tree-children closed">
            <a class="tree-item file" href="/docs/structure/kernel/ipc/mod.rs">
              <span class="indent-3"></span>
              <span class="icon-arrow invisible">▸</span>
              <span class="icon-file rs">RS</span>
              <span class="name">mod.rs</span>
              <span class="desc">Mailbox Queue & Dispatch</span>
            </a>
          </div>

          <!-- kernel/elf/ -->
          <div class="tree-item folder closed" @click="toggleFolder">
            <span class="indent-2"></span>
            <span class="icon-arrow">▾</span>
            <span class="icon-arrow-closed">▸</span>
            <span class="icon-folder">📁</span>
            <span class="name">elf</span>
            <span class="badge">Loader</span>
          </div>
          <div class="tree-children closed">
            <a class="tree-item file" href="/docs/structure/kernel/elf/mod.rs">
              <span class="indent-3"></span>
              <span class="icon-arrow invisible">▸</span>
              <span class="icon-file rs">RS</span>
              <span class="name">mod.rs</span>
              <span class="desc">ELF64 PT_LOAD Parser</span>
            </a>
          </div>

          <!-- kernel/core/ -->
          <div class="tree-item folder closed" @click="toggleFolder">
            <span class="indent-2"></span>
            <span class="icon-arrow">▾</span>
            <span class="icon-arrow-closed">▸</span>
            <span class="icon-folder">📁</span>
            <span class="name">core</span>
            <span class="badge">100% Rust</span>
          </div>
          <div class="tree-children closed">
            <a class="tree-item file" href="/docs/structure/kernel/core/lib.rs">
              <span class="indent-3"></span>
              <span class="icon-arrow invisible">▸</span>
              <span class="icon-file rs">RS</span>
              <span class="name">lib.rs</span>
              <span class="desc">kernel_main</span>
            </a>
          </div>
        </div>

        <!-- qos-kernel/tools/ -->
        <div class="tree-item folder closed" @click="toggleFolder">
          <span class="indent-1"></span>
          <span class="icon-arrow">▾</span>
          <span class="icon-arrow-closed">▸</span>
          <span class="icon-folder">📁</span>
          <span class="name">tools</span>
        </div>
        <div class="tree-children closed">
          <a class="tree-item file" href="/docs/structure/tools/build.sh">
            <span class="indent-2"></span>
            <span class="icon-arrow invisible">▸</span>
            <span class="icon-file sh">SH</span>
            <span class="name">build.sh</span>
          </a>
          <a class="tree-item file" href="/docs/structure/tools/run.sh">
            <span class="indent-2"></span>
            <span class="icon-arrow invisible">▸</span>
            <span class="icon-file sh">SH</span>
            <span class="name">run.sh</span>
          </a>
          <a class="tree-item file" href="/docs/structure/tools/debug.sh">
            <span class="indent-2"></span>
            <span class="icon-arrow invisible">▸</span>
        <!-- qos-kernel/qos_api/ -->
        <div class="tree-item folder closed" @click="toggleFolder">
          <span class="indent-1"></span>
          <span class="icon-arrow">▾</span>
          <span class="icon-arrow-closed">▸</span>
          <span class="icon-folder">📁</span>
          <span class="name">qos_api</span>
        </div>
        <div class="tree-children closed">
          <div class="tree-item file">
            <span class="indent-2"></span>
            <span class="icon-arrow invisible">▸</span>
            <span class="icon-file rs">RS</span>
            <span class="name">lib.rs</span>
            <span class="desc">Syscall ABI</span>
          </div>
        </div>
      </div>

      <!-- 📁 user/ -->
      <div class="tree-item folder open" @click="toggleFolder">
        <span class="indent-0"></span>
        <span class="icon-arrow">▾</span>
        <span class="icon-arrow-closed">▸</span>
        <span class="icon-folder">📁</span>
        <span class="name">user</span>
        <span class="badge">Apps</span>
      </div>
      <div class="tree-children open">
        <a class="tree-item file" href="/docs/structure/user/hello">
          <span class="indent-1"></span>
          <span class="icon-arrow invisible">▸</span>
          <span class="icon-file rs">RS</span>
          <span class="name">hello (main.rs)</span>
          <span class="desc">First Real ELF Program</span>
        </a>
      </div>

      <!-- Root files -->
      <a class="tree-item file" href="/docs/structure/config_files/Cargo.toml">
        <span class="indent-0"></span>
        <span class="icon-arrow invisible">▸</span>
        <span class="icon-file toml">TOML</span>
        <span class="name">Cargo.toml</span>
      </a>
      <a class="tree-item file" href="/docs/structure/config_files/rust-toolchain.toml">
        <span class="indent-0"></span>
        <span class="icon-arrow invisible">▸</span>
        <span class="icon-file toml">TOML</span>
        <span class="name">rust-toolchain.toml</span>
      </a>
      <a class="tree-item file" href="/docs/structure/config_files/x86_64-qos-kernel.json">
        <span class="indent-0"></span>
        <span class="icon-arrow invisible">▸</span>
        <span class="icon-file json">JSON</span>
        <span class="name">x86_64-qos-kernel.json</span>
      </a>
      <a class="tree-item file" href="/docs/structure/config_files/Makefile">
        <span class="indent-0"></span>
        <span class="icon-arrow invisible">▸</span>
        <span class="icon-file make">MK</span>
        <span class="name">Makefile</span>
      </a>
    </div>
  </div>
</div>
</template>

<script setup>
function toggleFolder(event) {
  const el = event.currentTarget;
  const isOpen = el.classList.contains('open');
  el.classList.toggle('open', !isOpen);
  el.classList.toggle('closed', isOpen);
  const children = el.nextElementSibling;
  if (children && children.classList.contains('tree-children')) {
    children.classList.toggle('open', !isOpen);
    children.classList.toggle('closed', isOpen);
  }
}
</script>

<style scoped>
.vscode-explorer-wrapper {
  display: flex;
  justify-content: center;
  margin: 2rem 0;
}
.vscode-explorer {
  width: 100%;
  max-width: 680px;
  background: var(--vp-c-bg-soft);
  border: 1px solid var(--vp-c-divider);
  border-radius: 12px;
  overflow: hidden;
  font-family: 'JetBrains Mono', 'Fira Code', monospace;
  font-size: 0.88rem;
  direction: ltr;
}
.explorer-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 10px 16px;
  background: var(--vp-c-bg);
  border-bottom: 1px solid var(--vp-c-divider);
  font-size: 0.72rem;
  font-weight: 700;
  letter-spacing: 0.08em;
  color: var(--vp-c-text-3);
  text-transform: uppercase;
}
.explorer-project {
  color: var(--vp-c-brand-1);
  font-size: 0.75rem;
  font-weight: 600;
  letter-spacing: normal;
}
.explorer-tree {
  padding: 8px 0;
}
.tree-item {
  display: flex;
  align-items: center;
  gap: 4px;
  padding: 5px 12px 5px 0;
  cursor: pointer;
  user-select: none;
  text-decoration: none !important;
  color: var(--vp-c-text-1);
  transition: background 0.1s;
  border-radius: 0;
  white-space: nowrap;
}
.tree-item:hover {
  background: var(--vp-c-bg-mute);
  text-decoration: none !important;
}
.tree-item.file { cursor: pointer; }

.indent-0 { display: inline-block; width: 12px; flex-shrink: 0; }
.indent-1 { display: inline-block; width: 28px; flex-shrink: 0; }
.indent-2 { display: inline-block; width: 44px; flex-shrink: 0; }
.indent-3 { display: inline-block; width: 60px; flex-shrink: 0; }

.icon-arrow, .icon-arrow-closed {
  font-size: 0.6rem;
  width: 14px;
  text-align: center;
  flex-shrink: 0;
  color: var(--vp-c-text-2);
}
.icon-arrow.invisible { visibility: hidden; }

.tree-item.open .icon-arrow-closed { display: none; }
.tree-item.open .icon-arrow { display: inline-block; }
.tree-item.closed .icon-arrow { display: none; }
.tree-item.closed .icon-arrow-closed { display: inline-block; }

.icon-folder { font-size: 0.9rem; flex-shrink: 0; }
.tree-item .name { flex-shrink: 0; color: var(--vp-c-text-1); }
.tree-item.folder .name { font-weight: 600; }

.tree-item .desc {
  font-size: 0.72rem;
  color: var(--vp-c-text-3);
  margin-left: 8px;
  overflow: hidden;
  text-overflow: ellipsis;
}

.icon-file {
  font-size: 0.6rem;
  font-weight: 800;
  padding: 1px 4px;
  border-radius: 3px;
  flex-shrink: 0;
  letter-spacing: 0.02em;
}
.icon-file.rs   { background: #b7410e22; color: #f46800; border: 1px solid #f4680030; }
.icon-file.asm  { background: #6e40c922; color: #a78bfa; border: 1px solid #a78bfa30; }
.icon-file.sh   { background: #16a34a22; color: #4ade80; border: 1px solid #4ade8030; }
.icon-file.toml { background: #0ea5e922; color: #38bdf8; border: 1px solid #38bdf830; }
.icon-file.json { background: #eab30822; color: #fbbf24; border: 1px solid #fbbf2430; }
.icon-file.ld   { background: #64748b22; color: #94a3b8; border: 1px solid #94a3b830; }
.icon-file.make { background: #dc262622; color: #f87171; border: 1px solid #f8717130; }

.badge {
  font-size: 0.65rem;
  font-weight: 700;
  padding: 1px 6px;
  border-radius: 99px;
  margin-left: 6px;
  background: var(--vp-c-brand-soft);
  color: var(--vp-c-brand-1);
  font-family: 'Cairo', sans-serif;
  flex-shrink: 0;
}

.tree-children.closed { display: none; }
.tree-children.open   { display: block; }

a.tree-item { color: var(--vp-c-text-1) !important; }
</style>
