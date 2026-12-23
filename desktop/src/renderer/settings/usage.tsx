// Settings → Usage: what of the agents' plans is said by the gear, used or left; each plan's limits
// and when they start over; and where usage and time went.

import { useMemo } from 'react'
import { amountOf, resetOf, windowName } from '../../shared/agent-words'
import { AGENT_NAMES, type Window, isIn } from '../../shared/agents'
import { USAGE_SHOWN, type Config } from '../../shared/config'
import type { Setting } from '../../shared/edit'
import type { View } from '../../shared/protocol'
import { ago } from '../../shared/time'
import { Segments } from '../components/segments'
import { useNow } from '../clock'
import { useT } from '../i18n'
import { type Shown } from '../look'
import { Went } from './Went'
import { type Entry, useWords } from './entry'

/** Used past this, in percent, it's soon out. */
const NEARLY = 90

/** One limit of an agent's plan: a bar filled with what's used (or left), in figures, and when it
 * starts over. */
function Limit(props: { id: string; window: Window; at: number | undefined; shown: Config['inbox']['usage'] }) {
  const t = useT()
  const now = useNow()
  const { window: w, shown } = props
  const filled = shown === 'used' ? w.used : 100 - w.used
  const amount = amountOf(t, w, shown)
  const reset = resetOf(t, w, now)
  return (
    <>
      <span className="status limit" title={props.at === undefined ? undefined : t.agents.asOf(ago(t, props.at, now))}>
        <span>{amount}</span>
        {reset && <span className="limit-reset">{reset}</span>}
      </span>
      <div
        className="meter"
        role="meter"
        data-testid={props.id}
        data-nearly={w.used >= NEARLY ? '' : undefined}
        aria-labelledby={`setting-${props.id}`}
        aria-valuemin={0}
        aria-valuemax={100}
        aria-valuenow={filled}
        aria-valuetext={[amount, reset].filter(Boolean).join(', ')}
      >
        <span style={{ width: `${filled}%` }} />
      </div>
    </>
  )
}

export function useUsage(shown: Shown | null, write: (s: Setting) => void, view: View): Entry[] {
  const t = useT()
  const words = useWords()
  const { agents } = view
  const gear = shown?.settings.config.inbox.usage
  return useMemo(() => {
    if (!gear) return []
    const st = t.settings
    return [
      {
        category: 'usage',
        section: null,
        label: st.usage.label,
        id: 'usage-shown',
        words: words('usage'),
        control: (
          <Segments
            id="usage"
            labelledBy="setting-usage-shown"
            values={USAGE_SHOWN}
            labels={st.usageShown}
            value={gear}
            onChange={(v) => write({ kind: 'usage', value: v })}
          />
        ),
      },
      ...agents.filter(isIn).flatMap((agent) =>
        (agent.windows ?? []).map((window): Entry => {
          const id = `limit-${agent.id}-${window.minutes}`
          return {
            category: 'usage',
            section: AGENT_NAMES[agent.id],
            label: windowName(t, window.minutes),
            id,
            words: words('plan'),
            control: <Limit id={id} window={window} at={agent.windows_at} shown={gear} />,
          }
        }),
      ),
      {
        category: 'usage',
        section: st.went.label,
        label: st.went.label,
        id: 'went',
        words: words('went'),
        wide: true,
        control: <Went />,
      },
    ]
  }, [gear, t, words, write, agents])
}
