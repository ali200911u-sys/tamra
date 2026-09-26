import { createContentLoader } from 'vitepress'

export default createContentLoader('docs/nawah/milestones/*-milestone.md', {
  transform(raw) {
    return raw.map(({ url, frontmatter }) => {
      let d = frontmatter.date || 'بدون تاريخ';
      let t = frontmatter.time;
      let tz = frontmatter.timezone;

      if (d.includes(' ')) {
        let parts = d.split(' ');
        d = parts[0]; 
        
        if (!t && parts.length >= 2) {
          if (parts.length === 2) {
            t = parts[1];
          } else if (parts[parts.length - 1].includes('GMT') || parts[parts.length - 1].includes('UTC')) {
            t = parts.slice(1, -1).join(' ');
            if (!tz) tz = parts[parts.length - 1];
          } else {
             t = parts.slice(1).join(' ');
          }
        }
      }

      if (t) {
        // إزالة الثواني أولاً
        t = t.replace(/(:\d{2}):\d{2}/, '$1');
        
        // تحويل نظام 24 ساعة إلى نظام 12 ساعة (AM/PM)
        if (!t.toLowerCase().includes('am') && !t.toLowerCase().includes('pm')) {
          let timeParts = t.split(':');
          if (timeParts.length >= 2) {
            let hour = parseInt(timeParts[0]);
            let minute = timeParts[1];
            let ampm = hour >= 12 ? 'PM' : 'AM';
            hour = hour % 12;
            hour = hour ? hour : 12; // الصفر يصبح 12
            let hourStr = hour < 10 ? '0' + hour : hour;
            t = `${hourStr}:${minute} ${ampm}`;
          }
        }
      }

      return {
        title: frontmatter.title || 'بدون عنوان',
        url,
        date: d,
        time: t || 'بدون وقت',
        timezone: tz || 'GMT+3'
      }
    }).sort((a, b) => a.url.localeCompare(b.url))
  }
})
