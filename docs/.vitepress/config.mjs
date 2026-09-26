import { defineConfig } from 'vitepress'

export default defineConfig({
  title: "QOS",
  description: "توثيق نظام تشغيل QOS الموزع (QOS) من شركة Qtoom",
  srcDir: 'src',
  lang: 'ar',
  cleanUrls: true,

  head: [
    ['link', { rel: 'preconnect', href: 'https://fonts.googleapis.com' }],
    ['link', { rel: 'stylesheet', href: 'https://fonts.googleapis.com/css2?family=Cairo:wght@400;600;700&family=JetBrains+Mono:wght@400;500;800&display=swap' }],
    ['script', {}, `document.documentElement.setAttribute('dir','rtl')`],
    ['style', {}, `
      :root {
        direction: rtl;
      }
      .VPFooter {
        direction: rtl !important;
        text-align: center !important;
        display: flex !important;
        flex-direction: column !important;
        align-items: center !important;
        gap: 6px !important;
      }
      .VPFooter .message {
        direction: rtl !important;
        unicode-bidi: isolate !important;
        font-weight: 600;
        font-size: 0.9rem;
      }
      .VPFooter .copyright {
        direction: rtl !important;
        unicode-bidi: isolate !important;
        font-size: 0.82rem;
        opacity: 0.85;
      }
      .explorer-title {
        font-family: 'JetBrains Mono', monospace;
        font-size: 0.75rem;
        font-weight: 800;
        letter-spacing: 0.08em;
        color: var(--vp-c-brand-1);
      }
      .file-badge {
        font-family: 'JetBrains Mono', monospace;
        font-size: 0.6rem;
        font-weight: 800;
        padding: 1px 4px;
        border-radius: 3px;
        margin-left: 4px;
        letter-spacing: 0.02em;
        display: inline-block;
      }
      .file-badge.rs   { background: #b7410e22; color: #f46800; border: 1px solid #f4680030; }
      .file-badge.asm  { background: #6e40c922; color: #a78bfa; border: 1px solid #a78bfa30; }
      .file-badge.sh   { background: #16a34a22; color: #4ade80; border: 1px solid #4ade8030; }
      .file-badge.toml { background: #0ea5e922; color: #38bdf8; border: 1px solid #38bdf830; }
      .file-badge.json { background: #eab30822; color: #fbbf24; border: 1px solid #fbbf2430; }
      .file-badge.ld   { background: #64748b22; color: #94a3b8; border: 1px solid #94a3b830; }
      .file-badge.make { background: #dc262622; color: #f87171; border: 1px solid #f8717130; }
    `]
  ],

  themeConfig: {
    siteTitle: 'QOS',
    logo: '/qos-logo.png',

    nav: [
      { text: 'الرئيسية', link: '/' },
      { text: 'اقرأ التوثيق', link: '/docs/' },
      { text: 'هيكل المشروع', link: '/docs/structure/' },
      { text: 'GitHub', link: 'https://github.com/qtoom' },
    ],

    sidebar: {
      '/docs/qos-kernel/': [
        {
          text: '🛡️ نواة QOS Kernel الدقيقة',
          items: [
            { text: 'نظرة عامة على النواة', link: '/docs/qos-kernel/intro' },
            { text: 'فهرس ملفات كود النواة', link: '/docs/qos-kernel/' },
            { text: '📁 هيكل المشروع الكامل', link: '/docs/structure/' },
            { text: '📂 التوثيق النصي الشامل', link: '/docs/folders_documentation' },
            { text: '📂 التوثيق النصي للمجلدات', link: '/docs/qos-kernel/folders_documentation' },
            { text: '🏆 سجل الإنجازات (Milestones)', link: '/docs/qos-kernel/milestones/' },
          ]
        }
      ],
      '/docs/services/': [
        {
          text: '⚙️ خوادم النظام System Services',
          items: [
            { text: 'نظرة عامة على الخوادم', link: '/docs/services/' },
            { text: '👑 خادم init (العملية الأم)', link: '/docs/services/init' },
            { text: '⌨️ خادم الإدخال input_server', link: '/docs/services/input_server' },
            { text: '🖼️ خادم الرسوميات display_server', link: '/docs/services/display_server' },
            { text: '💾 خادم الملفات vfs_server', link: '/docs/services/vfs_server' },
          ]
        }
      ],
      '/docs/apps/': [
        {
          text: '📱 التطبيقات والواجهات Apps',
          items: [
            { text: 'نظرة عامة على التطبيقات', link: '/docs/apps/' },
            { text: '💻 موجه الأوامر shell', link: '/docs/apps/shell' },
            { text: '🗂️ مدير الملفات file_manager', link: '/docs/apps/file_manager' },
            { text: '📝 محرر النصوص text_editor', link: '/docs/apps/text_editor' },
            { text: '👋 برنامج Hello World', link: '/docs/structure/user/hello' },
          ]
        }
      ],
      '/docs/qos-kernel/milestones/': [
        {
          text: '🏆 سجل الإنجازات',
          items: [
            { text: 'نظرة عامة', link: '/docs/qos-kernel/milestones/' },
            { text: '01 - الإقلاع وتجريد العتاد', link: '/docs/qos-kernel/milestones/01-milestone' },
            { text: '02 - PMM الذاكرة الفيزيائية', link: '/docs/qos-kernel/milestones/02-milestone' },
            { text: '03 - VMM الذاكرة الافتراضية', link: '/docs/qos-kernel/milestones/03-milestone' },
            { text: '04 - Heap allocator', link: '/docs/qos-kernel/milestones/04-milestone' },
            { text: '05 - Ring 3 & Context Switch', link: '/docs/qos-kernel/milestones/05-milestone' },
            { text: '06 - Mailbox IPC', link: '/docs/qos-kernel/milestones/06-milestone' },
            { text: '07 - IPC بين عمليتين', link: '/docs/qos-kernel/milestones/07-milestone' },
            { text: '08 - التحصين الأمني 5/5', link: '/docs/qos-kernel/milestones/08-milestone' },
            { text: '09 - محمل ELF64 و ABI', link: '/docs/qos-kernel/milestones/09-milestone' }
          ]
        }
      ],
      '/docs/structure/': [
        {
          text: '📁 هيكل مشروع QOS',
          items: [
            { text: 'خريطة مساحة العمل Workspace', link: '/docs/structure/' },
            { text: '🛡️ توثيق النواة QOS Kernel', link: '/docs/qos-kernel/' },
            { text: '⚙️ توثيق خوادم Services', link: '/docs/services/' },
            { text: '📱 توثيق تطبيقات Apps', link: '/docs/apps/' },
          ]
        }
      ],
      '/docs/qos-milestones/': [
        {
          text: '🏆 إنجازات نظام QOS',
          items: [
            { text: 'سجل الإنجازات', link: '/docs/qos-milestones/' },
            { text: '01 - اكتمال النواة بالكامل', link: '/docs/qos-milestones/01-milestone' },
            { text: '02 - خادم init_server (PID 1)', link: '/docs/qos-milestones/02-milestone' },
            { text: '03 - خادم الملفات vfs_server (PID 2)', link: '/docs/qos-milestones/03-milestone' },
            { text: '04 - SYS_GET_SENDER — IPC ثنائي الاتجاه', link: '/docs/qos-milestones/04-milestone' },
            { text: '05 - display_server — خادم الشاشة (PID 3)', link: '/docs/qos-milestones/05-milestone' },
          ]
        }
      ],
      '/': [
        {
          text: '📚 توثيق QOS',
          items: [
            { text: 'بوابة التوثيق الرئيسية', link: '/docs/' },
            { text: '🛡️ النواة الدقيقة QOS Kernel', link: '/docs/qos-kernel/' },
            { text: '⚙️ خوادم النظام Services', link: '/docs/services/' },
            { text: '📱 التطبيقات والواجهات Apps', link: '/docs/apps/' },
            { text: '📁 هيكل المشروع الكامل', link: '/docs/structure/' },
            { text: '📂 التوثيق النصي الشامل', link: '/docs/folders_documentation' },
            { text: '🏆 سجل الإنجازات', link: '/docs/qos-milestones/' },
          ]
        }
      ]
    },

    footer: {
      message: 'مبني بـ ❤️ بلغة Rust',
      copyright: 'حقوق النشر © 2026 Qtoom — جميع الحقوق محفوظة'
    },

    search: { provider: 'local' },
    socialLinks: [{ icon: 'github', link: 'https://github.com/qtoom' }],
    outline: { label: 'في هذه الصفحة', level: [2, 3] },
    docFooter: { prev: 'السابق', next: 'التالي' },
    returnToTopLabel: 'العودة للأعلى',
    sidebarMenuLabel: 'القائمة',
    darkModeSwitchLabel: 'المظهر',
    lightModeSwitchTitle: 'الوضع الفاتح',
    darkModeSwitchTitle: 'الوضع الداكن',
  }
})
