// Links in the prompt: what counts as one, and what a page says of itself for its chip (read from
// its HTML, never run).

/** `text` is a single web link (pasted or typed), and nothing else. */
export function isLink(text: string): boolean {
  const t = text.trim()
  if (!/^https?:\/\/\S+$/i.test(t)) return false
  try {
    const u = new URL(t)
    return (u.protocol === 'https:' || u.protocol === 'http:') && u.hostname !== ''
  } catch {
    return false
  }
}

/** What a page says of itself: its title, site, a line about it, and its icon's address. */
interface PageInfo {
  title: string | null
  site: string | null
  description: string | null
  icon: string | null
}

const ENTITIES: Record<string, string> = { amp: '&', lt: '<', gt: '>', quot: '"', apos: "'", nbsp: ' ' }

/** `s` with HTML's character references read, and its spaces made single. */
function plain(s: string): string {
  return s
    .replace(/&(#x[0-9a-f]+|#\d+|[a-z]+);/gi, (whole, ref: string) => {
      if (ref[0] === '#') {
        const n = ref[1] === 'x' || ref[1] === 'X' ? parseInt(ref.slice(2), 16) : parseInt(ref.slice(1), 10)
        return Number.isFinite(n) && n > 0 && n <= 0x10ffff ? String.fromCodePoint(n) : whole
      }
      const name = ref.toLowerCase()
      return Object.hasOwn(ENTITIES, name) ? ENTITIES[name] : whole
    })
    .replace(/\s+/g, ' ')
    .trim()
}

/** An attribute's value in a tag's text (quoted or not). */
function attr(tag: string, name: string): string | null {
  const m = new RegExp(`\\s${name}\\s*=\\s*(?:"([^"]*)"|'([^']*)'|([^\\s>]+))`, 'i').exec(tag)
  return m ? (m[1] ?? m[2] ?? m[3] ?? null) : null
}

/** What `html` (a page at `base`) says of itself: Open Graph's tags first, then its title and
 * description; its icon, as a whole address. At most 300 characters of each. */
export function pageInfo(html: string, base: string): PageInfo {
  const end = html.search(/<\/head>/i)
  const head = end < 0 ? html : html.slice(0, end)
  const metas = head.match(/<meta\b[^>]*>/gi) ?? []
  const meta = (...names: string[]) => {
    for (const tag of metas) {
      const key = (attr(tag, 'property') ?? attr(tag, 'name') ?? '').toLowerCase()
      if (names.includes(key)) {
        const v = attr(tag, 'content')
        if (v && plain(v)) return plain(v).slice(0, 300)
      }
    }
    return null
  }
  const title = /<title[^>]*>([\s\S]*?)<\/title>/i.exec(head)?.[1]
  const icons = (head.match(/<link\b[^>]*>/gi) ?? []).filter((tag) =>
    /(^|\s)(icon|apple-touch-icon)(\s|$)/i.test(attr(tag, 'rel') ?? ''),
  )
  // The page's own icon, the plainer kind first (an apple-touch-icon is big).
  const icon = [...icons].sort(
    (a, b) => Number(/apple/i.test(attr(a, 'rel') ?? '')) - Number(/apple/i.test(attr(b, 'rel') ?? '')),
  )[0]
  const href = icon ? attr(icon, 'href') : null
  let iconUrl: string | null = null
  if (href) {
    try {
      const u = new URL(plain(href), base)
      if (u.protocol === 'https:' || u.protocol === 'http:') iconUrl = u.href
    } catch {
      iconUrl = null
    }
  }
  return {
    title: meta('og:title', 'twitter:title') ?? (title && plain(title) ? plain(title).slice(0, 300) : null),
    site: meta('og:site_name'),
    description: meta('og:description', 'twitter:description', 'description'),
    icon: iconUrl,
  }
}
