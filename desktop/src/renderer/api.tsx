import { createContext, useContext } from 'react'
import type { PicoApi } from '../shared/api'

/** The app, as this window can reach it: `window.pico` in the app, a stand-in in tests. */
export const ApiContext = createContext<PicoApi | null>(null)

export function useApi(): PicoApi {
  const api = useContext(ApiContext)
  if (!api) throw new Error('no Pico API: render inside <ApiContext value={...}>')
  return api
}
