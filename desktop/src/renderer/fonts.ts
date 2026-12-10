// The font families installed on this Mac, for the font picker: Chromium's Local Font Access API
// (the main process grants it the permission, and nothing else).

import { useEffect, useState } from 'react'

interface LocalFont {
  family: string
}

declare global {
  interface Window {
    queryLocalFonts?: () => Promise<LocalFont[]>
  }
}

let families: Promise<string[]> | null = null

/** The families, once: sorted, each once, without the system's hidden ones (".SF NS"). */
function load(): Promise<string[]> {
  families ??= (window.queryLocalFonts?.() ?? Promise.resolve([]))
    .then((fonts) =>
      [...new Set(fonts.map((f) => f.family))].filter((f) => !f.startsWith('.')).sort((a, b) => a.localeCompare(b)),
    )
    .catch(() => [])
  return families
}

export function useFontFamilies(): string[] {
  const [list, setList] = useState<string[]>([])
  useEffect(() => {
    let live = true
    void load().then((l) => live && setList(l))
    return () => {
      live = false
    }
  }, [])
  return list
}
