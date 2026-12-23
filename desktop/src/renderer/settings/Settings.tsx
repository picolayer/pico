// Settings: categories on the left, with search above them; settings on the right, each a label
// and its control, nothing to explain (a setting that needs explaining shouldn't be one). How this
// Mac's app looks and behaves is written into config.toml (keeping your comments); the app then
// applies the file, so a change made here or in the file looks the same. How Pico works is the hub's,
// the same on every device.
// Search finds a setting by its words in Pico's language, or in English.

import { Bot, Gauge, Inbox as InboxIcon, Palette, Search, Settings as Gear, ShieldCheck, Undo2 } from 'lucide-react'
import { Fragment, type ReactNode, startTransition, useCallback, useEffect, useRef, useState } from 'react'
import { type Category } from '../../shared/api'
import type { Setting } from '../../shared/edit'
import { type Messages, messages } from '../../shared/i18n'
import { whyOf } from '../../shared/panel'
import type { Change } from '../../shared/protocol'
import { useApi } from '../api'
import { useT } from '../i18n'
import { usePainted, useSettings } from '../look'
import { Input } from '@/components/ui/input'
import { useEntries } from './entries'
import type { Entry, Restore } from './entry'
import { useHubView, useLook } from './hooks'

const CATEGORIES: { id: Category; icon: ReactNode }[] = [
  { id: 'general', icon: <Gear size={14} /> },
  { id: 'appearance', icon: <Palette size={14} /> },
  { id: 'inbox', icon: <InboxIcon size={14} /> },
  { id: 'agents', icon: <Bot size={14} /> },
  { id: 'usage', icon: <Gauge size={14} /> },
  { id: 'permissions', icon: <ShieldCheck size={14} /> },
]

const en = messages('en')

/** Whether `e` matches every word of `query`, in `t`'s language or in English. */
function matches(t: Messages, e: Entry, query: string): boolean {
  const category = `${t.settings.categories[e.category]} ${en.settings.categories[e.category]}`
  const text = `${e.label} ${e.words} ${e.section ?? ''} ${category}`.toLocaleLowerCase()
  return query
    .toLocaleLowerCase()
    .split(/\s+/)
    .filter(Boolean)
    .every((w) => text.includes(w))
}

export function Settings() {
  const api = useApi()
  const t = useT()
  const shown = useSettings()
  const [category, setCategory] = useState<Category>('general')
  const [query, setQuery] = useState('')
  const [error, setError] = useState<string | null>(null)
  const search = useRef<HTMLInputElement>(null)
  // Opened at a category (and a section in it: Edit snooze options).
  // A new one each time, so it's brought into sight each time it's asked for.
  const [sought, setSought] = useState<{ section: string } | null>(null)
  useEffect(
    () =>
      api.onCategory((c, section) => {
        setQuery('')
        setCategory(c)
        setSought(section ? { section } : null)
      }),
    [api],
  )
  // Each category starts at its top, however far down the last one was.
  const content = useRef<HTMLElement>(null)
  useEffect(() => {
    content.current?.scrollTo(0, 0)
  }, [category])
  useEffect(() => {
    if (sought) document.getElementById(`setting-${sought.section}`)?.scrollIntoView({ block: 'start' })
  }, [sought])
  // The window is called what it shows, as a Mac app's settings are: a screen reader says it.
  const shownName = query.trim() ? t.settings.search : t.settings.categories[category]
  useEffect(() => {
    document.title = shownName
  }, [shownName])
  // Once it has drawn itself in the theme, the window can show.
  usePainted(shown !== null)
  // The other categories are made once the first has been drawn, as a transition (a click or a key
  // comes first), and then only shown or hidden: moving to one is at once, the first time too.
  // (Activity would hide them, but takes their effects down and puts them back at every move: a
  // category's lists then measure every item again.)
  const [allMade, setAllMade] = useState(false)
  const ready = shown !== null
  useEffect(() => {
    if (!ready) return
    const frame = requestAnimationFrame(() => setTimeout(() => startTransition(() => setAllMade(true))))
    return () => cancelAnimationFrame(frame)
  }, [ready])
  // ⌘F searches, as in Mac apps.
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.metaKey && e.key.toLowerCase() === 'f') {
        e.preventDefault()
        search.current?.focus()
        search.current?.select()
      }
    }
    window.addEventListener('keydown', onKey)
    return () => window.removeEventListener('keydown', onKey)
  }, [])

  const write = useCallback((s: Setting) => void api.set(s).then(setError), [api])
  const view = useHubView()
  useLook(category === 'agents' || category === 'usage')
  const change = useCallback((c: Change) => void api.change(c).then((p) => setError(p && whyOf(t, p))), [api, t])
  const entries = useEntries(shown, write, view, change)

  if (!shown) return null
  const searching = query.trim() !== ''
  const found = searching ? entries.filter((e) => matches(t, e, query)) : entries
  return (
    <div className="frame">
      <nav className="sidebar">
        <div className="search">
          <Search size={13} />
          <Input
            ref={search}
            data-testid="settings-search"
            aria-label={t.settings.searchSettings}
            placeholder={t.settings.search}
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            onKeyDown={(e) => {
              if (e.key === 'Escape') {
                e.preventDefault()
                if (query) setQuery('')
                else search.current?.blur()
              }
            }}
          />
        </div>
        {CATEGORIES.map((c) => (
          <button
            type="button"
            key={c.id}
            data-testid={`category-${c.id}`}
            className={!searching && c.id === category ? 'selected' : ''}
            aria-current={!searching && c.id === category ? 'page' : undefined}
            onClick={() => {
              setQuery('')
              setCategory(c.id)
            }}
          >
            {c.icon}
            {t.settings.categories[c.id]}
          </button>
        ))}
      </nav>
      <main className="content" ref={content}>
        {!searching && <h1>{t.settings.categories[category]}</h1>}
        {(shown.notice ?? error) && <div className="notice">{shown.notice ?? error}</div>}
        {searching && found.length === 0 && <div className="nothing">{t.settings.noResults(query.trim())}</div>}
        {CATEGORIES.map((c) => {
          const rows = found.filter((e) => e.category === c.id)
          const visible = searching ? rows.length > 0 : c.id === category
          if (!visible && !allMade) return null
          return (
            <Fragment key={c.id}>
              <div className="category" data-testid={`settings-${c.id}`} hidden={!visible}>
                {searching && <h1>{t.settings.categories[c.id]}</h1>}
                {sections(rows).map(([section, sectionRows]) => (
                  <section key={section ?? ''}>
                    {section && <SectionHead name={section} restore={sectionRows.find((e) => e.restore)?.restore} />}
                    <div className="group">
                      {sectionRows.map((e) =>
                        e.wide ? (
                          <Fragment key={e.id}>{e.control}</Fragment>
                        ) : (
                          <div key={e.id} className="setting">
                            <div className="label" id={`setting-${e.id}`}>
                              {e.label}
                            </div>
                            <div className="control">{e.control}</div>
                          </div>
                        ),
                      )}
                    </div>
                  </section>
                ))}
              </div>
            </Fragment>
          )
        })}
      </main>
    </div>
  )
}

/** A section's name, and its ↺ back to the defaults if it has one. */
function SectionHead(props: { name: string; restore?: Restore }) {
  const t = useT()
  const { restore } = props
  return (
    <div className="section-head">
      <h2>{props.name}</h2>
      {restore && (
        <button
          type="button"
          className="icon restore"
          data-testid={`${restore.id}-defaults`}
          aria-label={t.settings.restore(props.name)}
          title={t.settings.restore(props.name)}
          disabled={restore.done}
          onClick={restore.run}
        >
          <Undo2 size={13} />
        </button>
      )}
    </div>
  )
}

/** `entries` by section, in the order they come. */
function sections(entries: Entry[]): [string | null, Entry[]][] {
  const out: [string | null, Entry[]][] = []
  for (const e of entries) {
    const last = out[out.length - 1]
    if (last && last[0] === e.section) last[1].push(e)
    else out.push([e.section, [e]])
  }
  return out
}
