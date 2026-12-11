// The language a window speaks, for everything in it: `useT()` gives its catalog (shared/i18n).
// The page is marked with it (lang, for screen readers' voices and the system's fonts; dir, for
// a language written right to left), and Base UI's popups open the way it reads.

import { DirectionProvider } from '@base-ui/react/direction-provider'
import { type ReactNode, createContext, useContext, useEffect, useInsertionEffect, useState } from 'react'
import { type Language, type Messages, direction, messages } from '../shared/i18n'
import { useApi } from './api'

const T = createContext<Messages>(messages('en'))

/** The words this window speaks. */
export function useT(): Messages {
  return useContext(T)
}

/** `children`, speaking the language the settings say (English until they've come). */
export function Speaking(props: { children: ReactNode }) {
  const api = useApi()
  const [language, setLanguage] = useState<Language>('en')
  useEffect(() => {
    let live = true
    void api.settings().then((s) => live && setLanguage(s.language))
    const off = api.onSettings((s) => setLanguage(s.language))
    return () => {
      live = false
      off()
    }
  }, [api])
  return <Localized language={language}>{props.children}</Localized>
}

/** `children`, speaking `language`. */
export function Localized(props: { language: Language; children: ReactNode }) {
  const dir = direction(props.language)
  // Before anything in it is measured (layout effects run children first): the prompt places its
  // caret by which way the page reads.
  useInsertionEffect(() => {
    document.documentElement.lang = props.language
    document.documentElement.dir = dir
  }, [props.language, dir])
  return (
    <T.Provider value={messages(props.language)}>
      <DirectionProvider direction={dir}>{props.children}</DirectionProvider>
    </T.Provider>
  )
}
