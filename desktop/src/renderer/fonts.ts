// The font families installed on this Mac, for the font picker.

import { useEffect, useState } from 'react'
import { useApi } from './api'

/** The families, as they are when this first shows. */
export function useFontFamilies(): string[] {
  const api = useApi()
  const [families, setFamilies] = useState<string[]>([])
  useEffect(() => {
    let live = true
    void api.fonts().then((found) => live && setFamilies(found))
    return () => {
      live = false
    }
  }, [api])
  return families
}
