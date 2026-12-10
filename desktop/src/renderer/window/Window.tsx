// The window: a sidebar on the left like Linear's (the places Pico has, Settings at the bottom),
// and the open place beside it, under its name. The inbox is the one place so far.

import { Inbox as InboxIcon, Settings as Gear } from 'lucide-react'
import { useApi } from '../api'
import { Inbox } from '../inbox/Inbox'
import { usePainted, useSettings } from '../look'

export function Window() {
  const api = useApi()
  const shown = useSettings()
  usePainted(shown !== null)
  return (
    <div className="window" data-testid="window">
      <nav className="sidebar">
        <button type="button" className="selected" data-testid="place-inbox">
          <InboxIcon size={14} />
          Inbox
        </button>
        <button type="button" className="end" data-testid="open-settings" onClick={() => api.openSettings()}>
          <Gear size={14} />
          Settings
        </button>
      </nav>
      <main className="place">
        <header>Inbox</header>
        <Inbox notice={shown?.notice ?? null} />
      </main>
    </div>
  )
}
