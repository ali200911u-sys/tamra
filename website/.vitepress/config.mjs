import { defineConfig } from 'vitepress'

export default defineConfig({
  title: "QOS OS",
  description: "نظام تشغيل حديث موزع فائق الأمان",
  dir: 'rtl',
  lang: 'ar-SA',
  cleanUrls: true,
  themeConfig: {
    // تخصيص صفحة 404 (OS Style)
    notFound: {
      title: 'Kernel Panic (404)',
      quote: 'يبدو أنك وصلت إلى عنوان غير موجود في الذاكرة (Page Fault)! لا تقلق، لم ينهار النظام، يمكنك العودة بأمان.',
      linkLabel: 'العودة',
      linkText: 'إعادة التشغيل (العودة للرئيسية)',
      code: '0x00000404'
    },

    nav: [
      { text: 'الرئيسية', link: '/' },
      { text: 'التنزيل', link: '/download/' },
      { text: 'التوثيق', link: '/docs/' },
      { text: 'الإنجازات', link: '/milestones/' }
    ],
    // إيقاف الشريط الجانبي بالكامل
    sidebar: false,
    // إيقاف شريط المحتويات (On this page) لأنه يأخذ مساحة باللغة الإنجليزية
    outline: false,
    socialLinks: [
      { icon: 'github', link: 'https://github.com/qtoom/qos' }
    ],
    search: {
      provider: 'local'
    },
    footer: {
      message: 'تم تطويره بحب بواسطة مجتمع Qtoom.',
      copyright: 'جميع الحقوق محفوظة © QOS OS'
    }
  }
})
