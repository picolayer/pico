// The settings as this window draws them: the look (from the theme, the mode or the system's,
// the font if it's installed) applied as CSS variables, and what's wrong to show until fixed.

import { useEffect, useLayoutEffect, useMemo, useState } from 'react'
import type { Settings } from '../shared/api'
import { type Look, cssVariables, look as lookOf } from '../shared/look'
import { useApi } from './api'

/** Whether `family` is installed: text in it measures differently from the fallbacks. */
export function fontInstalled(family: string): boolean {
  const ctx = document.createElement('canvas').getContext('2d')
  if (!ctx) return true
  const sample = 'mmmmmmmmmmlli1WQ@#'
  return ['monospace', 'serif', 'sans-serif'].some((base) => {
    ctx.font = `72px ${base}`
    const fallback = ctx.measureText(sample).width
    ctx.font = `72px "${family.replace(/"/g, '')}", ${base}`
    return ctx.measureText(sample).width !== fallback
  })
}

function useSystemDark(): boolean {
  const query = useMemo(() => window.matchMedia?.('(prefers-color-scheme: dark)'), [])
  const [dark, setDark] = useState(() => query?.matches ?? false)
  useEffect(() => {
    if (!query) return
    const f = (e: MediaQueryListEvent) => setDark(e.matches)
    query.addEventListener('change', f)
    return () => query.removeEventListener('change', f)
  }, [query])
  return dark
}

export interface Shown {
  settings: Settings
  look: Look
  /** What's wrong with the settings, in one line, while something is. */
  notice: string | null
}

/** The settings, applied to this window. `dark` keeps it dark whatever the mode (the island is
 * black, like the notch it comes out of). */
export function useSettings(opts: { dark?: boolean } = {}): Shown | null {
  const api = useApi()
  const forceDark = opts.dark ?? false
  const [settings, setSettings] = useState<Settings | null>(null)
  const dark = useSystemDark()
  useEffect(() => {
    let live = true
    void api.settings().then((s) => live && setSettings(s))
    const off = api.onSettings(setSettings)
    return () => {
      live = false
      off()
    }
  }, [api])
  const shown = useMemo(() => {
    if (!settings) return null
    const a = settings.config.appearance
    const { look, problems } = lookOf(forceDark ? { ...a, mode: 'dark' } : a, settings.themes, dark, fontInstalled)
    const notice = [settings.notice, ...problems].filter(Boolean).join(' · ') || null
    return { settings, look, notice }
  }, [settings, dark, forceDark])
  useLayoutEffect(() => {
    if (!shown) return
    const root = document.documentElement
    // Everything changes in the same frame: controls that animate their colours would otherwise
    // trail the rest for a moment (a theme switch would flicker).
    const still = document.createElement('style')
    still.textContent = '*, *::before, *::after { transition: none !important; }'
    document.head.appendChild(still)
    for (const [k, v] of Object.entries(cssVariables(shown.look))) root.style.setProperty(k, v)
    // Light or dark as the settings say, whatever the system is: shadcn's dark: variants follow it.
    root.classList.toggle('dark', shown.look.dark)
    // Styles computed with transitions off, then transitions back for what you do next.
    void getComputedStyle(root).color
    requestAnimationFrame(() => still.remove())
  }, [shown])
  return shown
}

/** Once the window has drawn itself in the theme (`ready`), tell the app: it can show without a
 * flash. */
export function usePainted(ready: boolean): void {
  const api = useApi()
  useEffect(() => {
    if (ready) requestAnimationFrame(() => requestAnimationFrame(() => api.painted()))
  }, [api, ready])
}
