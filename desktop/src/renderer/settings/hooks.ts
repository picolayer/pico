// What Settings asks of the app as it shows: the hub's extensions, the ways to dictate, and what
// macOS allows Pico.

import { useCallback, useEffect, useMemo, useState } from 'react'
import { type Access, type Dictator, type Privacy } from '../../shared/api'
import { EMPTY_VIEW, type EntityOf, type View, apply } from '../../shared/protocol'
import { useApi } from '../api'

/** The extensions the hub knows, as they change: their fields are parts cards can show. */
export function useExtensions(): EntityOf<'extension'>[] {
  const api = useApi()
  const [view, setView] = useState<View>(EMPTY_VIEW)
  useEffect(
    () =>
      api.follow((m) => {
        if (m.kind === 'loaded') setView(m.view)
        else if (m.kind === 'patch') setView((v) => apply(v, m.patch))
      }),
    [api],
  )
  return useMemo(() => view.entities.filter((e): e is EntityOf<'extension'> => e.type === 'extension'), [view.entities])
}

/** Every way to dictate (macOS's, then those installed), asked again whenever Settings comes to
 * the front (one may have been installed meanwhile); the one set, even if it's gone, so it shows. */
export function useDictators(current: string): Dictator[] {
  const api = useApi()
  const [all, setAll] = useState<Dictator[]>([{ id: 'macos', name: 'macOS' }])
  useEffect(() => {
    const ask = () => void api.dictators().then(setAll)
    ask()
    window.addEventListener('focus', ask)
    return () => window.removeEventListener('focus', ask)
  }, [api])
  return useMemo(
    () => (all.some((d) => d.id === current) ? all : [...all, { id: current, name: current }]),
    [all, current],
  )
}

/** What macOS says of each permission Pico needs, asked again whenever Settings comes to the front
 * (it's changed in System Settings); null until it's said. */
export function usePermissions(): [Record<Privacy, Access> | null, (what: Privacy) => void] {
  const api = useApi()
  const [said, setSaid] = useState<Record<Privacy, Access> | null>(null)
  useEffect(() => {
    const look = () => void api.permissions().then(setSaid)
    look()
    window.addEventListener('focus', look)
    return () => window.removeEventListener('focus', look)
  }, [api])
  const ask = useCallback(
    (what: Privacy) =>
      void api.askPermission(what).then((access) => setSaid((s) => (s ? { ...s, [what]: access } : s))),
    [api],
  )
  return [said, ask]
}
