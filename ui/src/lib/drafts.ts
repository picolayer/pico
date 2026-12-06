// What you've typed and not sent yet, kept on this machine as you type: if the app quits or dies
// (a crash, an update, a restart), it's all there when it comes back.

const PROMPT_KEY = 'pico.draft'
const REPLY_PREFIX = 'pico.reply.'
/** What was last sent from the prompt: a kept draft that's the same was sent already. */
const SENT_KEY = 'pico.sent'

/** The prompt as you left it: its text, and the card it's a reply to (by item key), if any. */
export interface PromptDraft {
  text: string
  replyTo: string | null
}

export function keptPrompt(): PromptDraft {
  try {
    const kept = parsePrompt(localStorage.getItem(PROMPT_KEY))
    // A copy of what was sent already (another window kept it, or an old one came back): gone.
    if (kept.text.trim() && kept.text.trim() === localStorage.getItem(SENT_KEY)) return { text: '', replyTo: null }
    return kept
  } catch {
    // No storage: nothing kept.
    return { text: '', replyTo: null }
  }
}

/** A kept draft as stored (`null`: none). */
export function parsePrompt(raw: string | null): PromptDraft {
  try {
    const kept: unknown = JSON.parse(raw ?? 'null')
    if (kept && typeof kept === 'object' && 'text' in kept && typeof kept.text === 'string') {
      const replyTo = 'replyTo' in kept && typeof kept.replyTo === 'string' ? kept.replyTo : null
      return { text: kept.text, replyTo }
    }
  } catch {
    // Unreadable: nothing kept.
  }
  return { text: '', replyTo: null }
}

/** `text` was sent from the prompt: no kept copy of it comes back. */
export function keepSent(text: string): void {
  try {
    localStorage.setItem(SENT_KEY, text.trim())
  } catch {
    // No storage: nothing kept to come back either.
  }
}

export function keepPrompt(draft: PromptDraft): void {
  try {
    if (draft.text === '' && draft.replyTo === null) localStorage.removeItem(PROMPT_KEY)
    else localStorage.setItem(PROMPT_KEY, JSON.stringify(draft))
  } catch {
    // No storage (a private window): it lasts as long as the window.
  }
}

/** Whether a change to storage (from another window) is the prompt's. */
export function isPromptKey(key: string | null): boolean {
  return key === PROMPT_KEY
}

/** Your changes to card `card`'s drafted reply, or null if you haven't changed it. */
export function keptReply(card: number): string | null {
  try {
    return localStorage.getItem(REPLY_PREFIX + card)
  } catch {
    return null
  }
}

export function keepReply(card: number, text: string): void {
  try {
    localStorage.setItem(REPLY_PREFIX + card, text)
  } catch {
    // No storage: it lasts as long as the window.
  }
}

/** Let go of your changes to the replies of cards that are gone (sent, put away). */
export function forgetRepliesExcept(cards: ReadonlySet<number>): void {
  try {
    for (let i = localStorage.length - 1; i >= 0; i--) {
      const key = localStorage.key(i)
      if (key?.startsWith(REPLY_PREFIX) && !cards.has(Number(key.slice(REPLY_PREFIX.length)))) localStorage.removeItem(key)
    }
  } catch {
    // No storage: nothing kept to forget.
  }
}
