// What's left of your agents' plans, by the gear: how much of the tightest limit is used (or left:
// Settings → Usage), or, with nothing left, how long until there's more. A click opens Settings
// there. The hub learns it from the agents as they work; it's asked again as Pico comes up, a few
// minutes since the last time, for what you used outside Pico.

import { Hourglass } from 'lucide-react'
import { memo, useEffect, useMemo, useRef } from 'react'
import { gaugeSays } from '../../shared/agent-words'
import { gauge } from '../../shared/agents'
import type { View } from '../../shared/protocol'
import { useApi } from '../api'
import { useNow } from '../clock'
import { useT } from '../i18n'
import { useAppSettings } from '../settings-context'

/** How long what was last said is taken as it is. */
const FRESH_MS = 10 * 60_000

export const Gauge = memo(function Gauge({ agents, settings }: Pick<View, 'agents' | 'settings'>) {
  const api = useApi()
  const t = useT()
  const now = useNow()
  const shown = useAppSettings()?.config.inbox.usage ?? 'used'
  const asked = useRef(0)
  useEffect(
    () =>
      api.onShown(() => {
        if (Date.now() - asked.current < FRESH_MS) return
        asked.current = Date.now()
        api.look()
      }),
    [api],
  )
  const state = useMemo(() => gauge({ agents, settings }), [agents, settings])
  if (!state) return null
  const { short, whole } = gaugeSays(t, state, shown, now)
  return (
    <button
      type="button"
      className="gauge"
      data-testid="gauge"
      data-out={'out' in state ? '' : undefined}
      aria-label={whole}
      title={whole}
      onClick={() => api.openSettings('usage')}
    >
      {'out' in state && <Hourglass size={12} />}
      {short}
    </button>
  )
})
