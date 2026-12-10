// The spotlight panel: the inbox in a floating panel in the middle of the screen, put away by Esc
// or a click anywhere else.

import { useApi } from '../api'
import { Inbox } from '../inbox/Inbox'
import { usePainted, useSettings } from '../look'

export function Panel() {
  const api = useApi()
  const shown = useSettings()
  usePainted(shown !== null)
  return (
    // A click beside the panel, in the room for its shadow, puts it away like a click anywhere else.
    <div className="room" onMouseDown={(e) => e.target === e.currentTarget && api.dismiss()}>
      <div className="panel" data-testid="spotlight">
        <Inbox notice={shown?.notice ?? null} onDismiss={() => api.dismiss()} onSettings={() => api.openSettings()} />
      </div>
    </div>
  )
}
