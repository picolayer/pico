// Links to work shown as short mentions, like Notion's: a PR as `#21989`, a Linear or Jira
// issue as `ENG-123`, a Slack message as `Slack thread`, a Claude artifact by its title, each
// with its icon.

export type MentionKind = 'pr' | 'issue' | 'linear' | 'jira' | 'slack' | 'incident' | 'aws' | 'artifact'
export type Mention = { kind: MentionKind; text: string; /** Where it is, for the tooltip. */ where: string }

export function mention(url: string): Mention | null {
  let u: URL
  try {
    u = new URL(url)
  } catch {
    return null
  }
  const host = u.hostname.replace(/^www\./, '')
  const path = u.pathname.split('/').filter(Boolean)
  if (host === 'github.com' && path.length >= 4 && /^\d+$/.test(path[3]!)) {
    const where = `${path[0]}/${path[1]}`
    if (path[2] === 'pull') return { kind: 'pr', text: `#${path[3]}`, where }
    if (path[2] === 'issues') return { kind: 'issue', text: `#${path[3]}`, where }
  }
  if (host === 'linear.app' && path[1] === 'issue' && path[2]) {
    return { kind: 'linear', text: path[2].toUpperCase(), where: `Linear, ${path[0]}` }
  }
  if (host.endsWith('.atlassian.net') && path[0] === 'browse' && path[1]) {
    return { kind: 'jira', text: path[1].toUpperCase(), where: `Jira, ${host.split('.')[0]}` }
  }
  // An AWS console page: the resource's name (a queue, a function, a bucket, an alarm).
  if (host.endsWith('console.aws.amazon.com')) {
    const service = host.startsWith('s3.') ? 's3' : (path[0] ?? 'aws')
    const name = awsName(u)
    if (name) return { kind: 'aws', text: name, where: `AWS ${service.toUpperCase()}` }
  }
  // Better Stack: an incident (uptime) or an error.
  if (/(^|\.)(betterstack|betteruptime)\.com$/.test(host)) {
    const at = path.findIndex((p) => p === 'incidents' || p === 'errors')
    const id = at >= 0 ? path[at + 1] : undefined
    if (id) return { kind: 'incident', text: `#${id}`, where: path[at] === 'errors' ? 'Better Stack error' : 'Better Stack incident' }
  }
  if (isArtifact(host, path)) return { kind: 'artifact', text: ARTIFACT, where: ARTIFACT }
  if (host.endsWith('.slack.com') && path[0] === 'archives' && path[1]) {
    return { kind: 'slack', text: path[2] ? 'Slack thread' : 'Slack channel', where: `Slack, ${host.split('.')[0]}` }
  }
  return null
}

/** What a Claude artifact is called when nothing better is known. */
export const ARTIFACT = 'Claude artifact'

/** A Claude artifact: `claude.ai/artifact/<id>`, `claude.ai/public/artifacts/<id>`,
 * `claude.site/artifacts/<id>`. */
function isArtifact(host: string, path: string[]): boolean {
  if (host === 'claude.ai') return (path[0] === 'artifact' && !!path[1]) || (path[0] === 'public' && path[1] === 'artifacts' && !!path[2])
  if (host === 'claude.site' || host.endsWith('.claude.site')) return path[0] === 'artifacts' && !!path[1]
  return false
}

/** A link's mention, named by `title` when it's a Claude artifact and `title` says more than
 * its address or a generic "Claude Artifact" (a link's own words, the title it was given, or its
 * page's title). Other mentions keep their short names. */
export function mentionTitled(url: string, title?: string | null): Mention | null {
  const m = mention(url)
  if (!m || m.kind !== 'artifact') return m
  const t = title?.trim()
  if (!t || /^(claude\s+)?artifacts?$/i.test(t) || /^(https?:\/\/)?(www\.)?claude\.(ai|site)\//i.test(t) || url.includes(t)) return m
  return { ...m, text: t }
}

/** A link, short: its mention's text, or its site and path cut at 40 characters. */
export function shortLink(url: string): string {
  const m = mention(url)
  if (m) return m.text
  let u: URL
  try {
    u = new URL(url)
  } catch {
    return url
  }
  const site = u.hostname.replace(/^www\./, '')
  const shown = u.pathname.length > 1 ? site + u.pathname : site
  return shown.length > 40 ? shown.slice(0, 39) + '…' : shown
}

/** The resource an AWS console page shows: the last part of its route (`#/queues/<url>`,
 * `#/functions/<name>`, `/s3/buckets/<name>`, `#alarmsV2:alarm/<name>`). */
function awsName(u: URL): string | null {
  const route = decodeURIComponent(u.hash.replace(/^#\/?/, ''))
  const parts = (route || u.pathname)
    .split(/[/:]/)
    .map((p) => p.split('?')[0]!.trim())
    .filter(Boolean)
  const last = parts.at(-1)
  const generic = new Set(['home', 'v3', 'v2', 'dashboard', 'buckets', 'queues', 'functions', 'alarm', 'alarmsV2'])
  return last && !generic.has(last) && !last.includes('.amazonaws.com') ? last : null
}
