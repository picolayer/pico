// The spotlight panel: the inbox in a floating panel in the middle of the screen, put away by Esc
// or a click anywhere else.

import { useApi } from '../api'
import { FIRST_LOOK } from '../../shared/cards'
import { FIRST_SNOOZE } from '../../shared/snooze'
import { Inbox } from '../inbox/Inbox'
import { usePainted, useSettings } from '../look'

export function Panel() {
  const api = useApi()
  const shown = useSettings()
  usePainted(shown !== null)
  return (
    // A click beside the panel, in the room for its shadow, puts it away like a click anywhere else.
    <div className="room" onMouseDown={(e) => e.target === e.currentTarget && api.dismiss()}>
      <main className="panel" data-testid="spotlight">
        <Inbox
          notice={shown?.notice ?? null}
          cards={shown?.settings.config.inbox.cards ?? FIRST_LOOK}
          snooze={shown?.settings.config.inbox.snooze.options ?? FIRST_SNOOZE}
          onDismiss={() => api.dismiss()}
          onSettings={() => api.openSettings()}
        />
      </main>
    </div>
  )
}
