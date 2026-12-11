// The window: a sidebar on the left like Linear's (the places Pico has, Settings' icon at the
// bottom), and the place open beside it in a panel inset from the window's edges. The sidebar
// hides, with its button by the window's buttons or ⌃⌘S as in Mac apps, and stays as you left it.
// The inbox is the one place so far.

import { Inbox as InboxIcon, PanelLeft, Settings as Gear } from 'lucide-react'
import { useCallback, useEffect, useState } from 'react'
import { useApi } from '../api'
import { useT } from '../i18n'
import { FIRST_LOOK } from '../../shared/cards'
import { FIRST_SNOOZE } from '../../shared/snooze'
import { Inbox } from '../inbox/Inbox'
import { usePainted, useSettings } from '../look'

/** Where the window remembers whether its sidebar is hidden (this Mac's, not a setting). */
const SIDEBAR = 'pico.sidebar'

function useSidebar(): [boolean, () => void] {
  const [shown, setShown] = useState(() => {
    try {
      return localStorage.getItem(SIDEBAR) !== 'hidden'
    } catch {
      return true
    }
  })
  const toggle = useCallback(() => setShown((was) => !was), [])
  useEffect(() => {
    try {
      localStorage.setItem(SIDEBAR, shown ? 'shown' : 'hidden')
    } catch {
      // Not remembered: it's as you left it until the window closes.
    }
  }, [shown])
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.ctrlKey && e.metaKey && !e.altKey && !e.shiftKey && e.key.toLowerCase() === 's') {
        e.preventDefault()
        toggle()
      }
    }
    window.addEventListener('keydown', onKey)
    return () => window.removeEventListener('keydown', onKey)
  }, [toggle])
  return [shown, toggle]
}

export function Window() {
  const api = useApi()
  const t = useT()
  const shown = useSettings()
  usePainted(shown !== null)
  const [sidebar, toggleSidebar] = useSidebar()
  const sidebarLabel = sidebar ? t.inbox.hideSidebar : t.inbox.showSidebar
  // Beside the window's buttons, in the sidebar's top row or, without it, a strip across the top:
  // in the flow of a part the window moves by, as the sidebar's own buttons are, so clicks reach it.
  const toggle = (
    <div className="window-top">
      <button
        type="button"
        className="icon"
        data-testid="toggle-sidebar"
        aria-label={sidebarLabel}
        title={t.withKeys(sidebarLabel, '⌃⌘S')}
        onClick={toggleSidebar}
      >
        <PanelLeft size={15} />
      </button>
    </div>
  )
  return (
    <div className={`window frame${sidebar ? '' : ' no-sidebar'}`} data-testid="window">
      {!sidebar && toggle}
      {sidebar && (
        <nav className="sidebar">
          {toggle}
          <button type="button" className="selected" aria-current="page" data-testid="place-inbox">
            <InboxIcon size={14} />
            {t.inbox.heading}
          </button>
          <button
            type="button"
            className="icon end"
            data-testid="open-settings"
            aria-label={t.inbox.settings}
            title={t.withKeys(t.inbox.settings, '⌘,')}
            onClick={() => api.openSettings()}
          >
            <Gear size={15} />
          </button>
        </nav>
      )}
      <main className="place">
        <Inbox
          notice={shown?.notice ?? null}
          cards={shown?.settings.config.inbox.cards ?? FIRST_LOOK}
          snooze={shown?.settings.config.inbox.snooze.options ?? FIRST_SNOOZE}
        />
      </main>
    </div>
  )
}
