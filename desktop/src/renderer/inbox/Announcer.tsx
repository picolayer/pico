// What a screen reader is told as it happens, without moving the keyboard: a card arriving, an
// answer held, what's left showing as you find or filter. A polite live region, out of sight; the
// same words twice are said twice.

import { type ReactNode, useCallback, useState } from 'react'

export function useAnnouncer(): { region: ReactNode; announce: (text: string) => void } {
  const [said, setSaid] = useState({ text: '', n: 0 })
  const announce = useCallback((text: string) => setSaid((s) => ({ text, n: s.n + 1 })), [])
  const region = (
    <div className="sr-only" role="status" aria-live="polite" aria-atomic="true" data-testid="announced">
      <span key={said.n}>{said.text}</span>
    </div>
  )
  return { region, announce }
}
