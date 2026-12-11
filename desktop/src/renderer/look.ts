// The settings as this window draws them: the look (from the theme, the mode or the system's,
// contrast, colour vision and motion as asked or as macOS says, the font if it's installed)
// applied as CSS variables and the root's data-contrast and data-motion, and what's wrong to show
// until fixed.

import { useEffect, useLayoutEffect, useMemo, useState } from 'react'
import type { Settings } from '../shared/api'
import { messages } from '../shared/i18n'
import { type Look, cssVariables, look as lookOf } from '../shared/look'
import { useApi } from './api'

/** Whether `family` is installed: text in it measures differently from the fallbacks. */
function fontInstalled(family: string): boolean {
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

/** Whether the system matches `media` now, and as it changes. */
function useMedia(media: string): boolean {
  const query = useMemo(() => window.matchMedia?.(media), [media])
  const [matches, setMatches] = useState(() => query?.matches ?? false)
  useEffect(() => {
    if (!query) return
    const f = (e: MediaQueryListEvent) => setMatches(e.matches)
    query.addEventListener('change', f)
    return () => query.removeEventListener('change', f)
  }, [query])
  return matches
}

export interface Shown {
  settings: Settings
  look: Look
  /** What's wrong with the settings, in one line, while something is. */
  notice: string | null
}

/** The settings, applied to this window. */
export function useSettings(): Shown | null {
  const api = useApi()
  const [settings, setSettings] = useState<Settings | null>(null)
  const dark = useMedia('(prefers-color-scheme: dark)')
  const moreContrast = useMedia('(prefers-contrast: more)')
  const reducedMotion = useMedia('(prefers-reduced-motion: reduce)')
  useEffect(() => {
    let live = true
    void api.settings().then((s) => live && setSettings(s))
    const off = api.onSettings(setSettings)
    return () => {
      live = false
      off()
    }
  }, [api])
  const shown = useMemo((): Shown | null => {
    if (!settings) return null
    const system = { dark, moreContrast, reducedMotion }
    const { look, problems } = lookOf(settings.config, settings.themes, system, fontInstalled)
    const t = messages(settings.language)
    const said = [settings.notice, ...problems.map((p) => p(t))].filter((x): x is string => Boolean(x))
    const notice = said.length ? t.problems.joined(said) : null
    return { settings, look, notice }
  }, [settings, dark, moreContrast, reducedMotion])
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
    // More contrast draws more (a bar on the row picked, a wider focus ring); reduced motion draws
    // things where they end up (styles.css).
    root.dataset.contrast = shown.look.contrast
    root.dataset.motion = shown.look.reducedMotion ? 'reduced' : 'full'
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
