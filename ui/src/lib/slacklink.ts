// A Slack link, for the Slack app: `https://acme.slack.com/archives/C123/p1764666000000100`
// (`?thread_ts=…` for a reply) becomes `slack://channel?team=T…&id=C123&message=1764666000.000100`
// (and `&thread_ts=…`), which the app opens; a browser would open Slack's web app in a new tab.

/** The Slack app's link for `url` (a message, a thread's reply, or a channel), given the
 * workspace's id; null when it isn't a Slack link to one. */
export function slackAppLink(url: string, team: string): string | null {
  let u: URL
  try {
    u = new URL(url)
  } catch {
    return null
  }
  if (!u.hostname.endsWith('.slack.com')) return null
  const [archives, channel, p] = u.pathname.split('/').filter(Boolean)
  // Someone (`/team/U123`): a DM with them.
  if (archives === 'team' && channel && /^[UW][A-Z0-9]+$/.test(channel)) {
    return `slack://user?team=${encodeURIComponent(team)}&id=${channel}`
  }
  if (archives !== 'archives' || !channel || !/^[CDG][A-Z0-9]+$/.test(channel)) return null
  const base = `slack://channel?team=${encodeURIComponent(team)}&id=${channel}`
  if (!p) return base
  const digits = /^p(\d{7,})$/.exec(p)?.[1]
  if (!digits) return base
  const ts = `${digits.slice(0, -6)}.${digits.slice(-6)}`
  const thread = u.searchParams.get('thread_ts')
  return `${base}&message=${ts}${thread && thread !== ts ? `&thread_ts=${thread}` : ''}`
}

/** Where a card's Slack message came from, as links: who said it (a DM with them), and where
 * (the conversation). In the workspace of `message`, the message's own link; null without it. */
export function slackPlaces(source: {
  url?: string | null
  from_id?: string | null
  channel?: string | null
}): { person: string | null; place: string | null } {
  let host: string | null = null
  try {
    if (source.url) host = new URL(source.url).hostname
  } catch {
    host = null
  }
  if (!host?.endsWith('.slack.com')) return { person: null, place: null }
  return {
    person: source.from_id ? `https://${host}/team/${source.from_id}` : null,
    place: source.channel ? `https://${host}/archives/${source.channel}` : null,
  }
}
