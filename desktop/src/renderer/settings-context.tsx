// The settings, as the app last sent them: heard once per window and read by everything in it
// (the language, developer mode, the look).

import { type ReactNode, createContext, useContext, useEffect, useState } from 'react'
import type { Settings } from '../shared/api'
import { useApi } from './api'

const SettingsContext = createContext<Settings | null>(null)

/** The settings (null until they've come). */
export function useAppSettings(): Settings | null {
  return useContext(SettingsContext)
}

export function SettingsProvider(props: { children: ReactNode }) {
  const api = useApi()
  const [settings, setSettings] = useState<Settings | null>(null)
  useEffect(() => {
    let live = true
    // The first answer, unless newer settings came first.
    let heard = false
    void api.settings().then((s) => live && !heard && setSettings(s))
    const off = api.onSettings((s) => {
      heard = true
      setSettings(s)
    })
    return () => {
      live = false
      off()
    }
  }, [api])
  return <SettingsContext value={settings}>{props.children}</SettingsContext>
}
