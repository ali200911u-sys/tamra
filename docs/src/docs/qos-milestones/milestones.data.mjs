import { createContentLoader } from 'vitepress'

export default createContentLoader('docs/qos-milestones/*-milestone.md', {
  transform(raw) {
    return raw.map(({ url, frontmatter }) => {
      return {
        title: frontmatter.title || 'بدون عنوان',
        url,
        date: frontmatter.date || 'بدون تاريخ',
        time: frontmatter.time || 'بدون وقت',
        timezone: frontmatter.timezone || 'GMT+3'
      }
    }).sort((a, b) => a.url.localeCompare(b.url))
  }
})
