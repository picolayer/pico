// Every setting Settings shows, a category at a time. Each category makes its own again only when
// something it shows changes: not as Settings moves between them or searches.

import { useMemo } from 'react'
import type { Setting } from '../../shared/edit'
import type { Change, View } from '../../shared/protocol'
import { type Shown } from '../look'
import { useAgents } from './agents'
import { useAppearance } from './appearance'
import type { Entry } from './entry'
import { useGeneral } from './general'
import { useInbox } from './inbox'
import { useMacPermissions } from './permissions'
import { useUsage } from './usage'

/** Every setting, in the order Settings shows them: this Mac's (`shown`, changed by `write`) and the
 * hub's (in its `view`, changed by `change`). */
export function useEntries(
  shown: Shown | null,
  write: (s: Setting) => void,
  view: View,
  change: (c: Change) => void,
): Entry[] {
  const general = useGeneral(shown, write)
  const appearance = useAppearance(shown, write)
  const inbox = useInbox(shown, write, view, change)
  const agents = useAgents(view, change)
  const usage = useUsage(shown, write, view)
  const permissions = useMacPermissions()
  return useMemo(
    () => (shown ? [...general, ...appearance, ...inbox, ...agents, ...usage, ...permissions] : []),
    [shown, general, appearance, inbox, agents, usage, permissions],
  )
}
