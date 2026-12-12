// The inbox, as every view shows it: the prompt, with how you're looking at the inbox beside it
// (unread only, filters, display options) and what you're finding below it; then the cards, most
// urgent first, and what you've told Pico, newest first (or as the display options order and
// group them).
//
// Keys, with the cursor in the prompt: Return sends what you typed. ↑ and ↓ pick a row (typed or
// not). With nothing typed, → or Return opens the card picked, Return again takes its suggestion (a note's
// Done), ⌘1–⌘9 take any of its options, ← closes it, and ⌘Z takes back the last answer while it's
// held. ⌘S snoozes the card picked (Snooze.tsx). ⌘F finds, ⇧⌘F adds a filter, ⌘G shows the
// display options. Esc closes the card, then lets the row go, then clears what you typed, then
// closes Find, then puts Pico away where it goes away (`onDismiss`). In Find, Return goes to what it found and Esc clears it, then closes it.
//
// To a screen reader the prompt is a combo box over the inbox's list: the row picked is said as ↑
// and ↓ move (each whole, shared/spoken.ts), and what happens is said as it does (a card
// arriving, an answer held, what's left as you find or filter).

import {
  type KeyboardEvent,
  useCallback,
  useEffect,
  useEffectEvent,
  useId,
  useLayoutEffect,
  useMemo,
  useReducer,
  useRef,
  useState,
} from 'react'
import { Settings as Gear } from 'lucide-react'
import type { CardLook } from '../../shared/cards'
import { type Action, type Lens, SLOW_MS, ids, initial, reduce, whyOf } from '../../shared/panel'
import { type Answer, type Card, type Problem, isNew } from '../../shared/protocol'
import { type SnoozeOption, whenText } from '../../shared/snooze'
import { arrivalSpoken, said } from '../../shared/spoken'
import { useApi } from '../api'
import { useDeveloper } from '../developer'
import { useT } from '../i18n'
import { tick, useNow } from '../clock'
import { useAppSettings } from '../settings-context'
import { useAnnouncer } from './Announcer'
import { CustomSnooze } from './CustomSnooze'
import { FeedbackPopup } from './Feedback'
import { FilterChips, FindBar, LensButtons, type Popup, storeLens, storedLens } from './Lens'
import { inboxKey } from './keys'
import { Rows } from './Rows'
import { PeopleContext, PersonDialog } from './People'
import { PreviewsOn } from './Preview'
import { Previews } from './Previews'
import { Composer, type ComposerHandle, type Draft, uploadsOf } from './composer/Composer'
import { Tools } from './composer/Tools'
import { attaching, settled } from './composer/uploads'
import { SnoozeMenu } from './Snooze'

export function Inbox(props: {
  notice: string | null
  /** How cards look (Settings → Inbox → Cards). */
  cards: CardLook
  /** What a snooze menu offers (Settings → Inbox → Snooze). */
  snooze: SnoozeOption[]
  onDismiss?: () => void
  onSettings?: () => void
  /** Something opened over the inbox (a menu, a popover, a dialog), or closed. */
  onPopup?: (open: boolean) => void
  /** Something's typed in the prompt, or not any more. */
  onTyping?: (typing: boolean) => void
  /** Shown and in use (unless said otherwise): the island isn't while it goes back into the notch,
   * and then what's open over the inbox closes, so nothing is left floating where it was. */
  active?: boolean
}) {
  const api = useApi()
  const t = useT()
  const dev = useDeveloper()
  const { record } = dev
  const [state, dispatch] = useReducer(reduce, initial, (s) => ({ ...s, lens: storedLens() }))
  /** Something's in the prompt: text, or a chip. */
  const [typed, setTyped] = useState(false)
  const now = useNow()
  /** Why the last thing done with a card didn't take, by its key. */
  const [problems, setProblems] = useState<Record<string, string>>({})
  const prompt = useRef<HTMLDivElement>(null)
  const composer = useRef<ComposerHandle>(null)
  /** When to say a send is slow. */
  const slow = useRef<number | undefined>(undefined)
  useEffect(() => () => window.clearTimeout(slow.current), [])
  const scrollbar = useAppSettings()?.config.inbox.scrollbar ?? true
  // Looked up by key, made again only when an entity changes (so rows stay drawn otherwise).
  const entities = useMemo(() => new Map(state.view.entities.map((e) => [e.key, e])), [state.view.entities])
  // Every message a card came from, by key, for its popup.
  const messages = useMemo(
    () => new Map(state.view.cards.flatMap((c) => c.sources ?? []).map((m) => [m.key, m])),
    [state.view.cards],
  )
  /** The person whose card is open (while the popup is theirs), by key. */
  const [person, setPerson] = useState<string | null>(null)
  const found = person ? entities.get(person) : undefined
  const shownPerson = found?.type === 'person' ? found : undefined
  const personCards = shownPerson
    ? state.view.cards.filter(
        (c) => c.about?.includes(shownPerson.key) || c.sources?.some((m) => m.person === shownPerson.key),
      )
    : []
  const find = useRef<HTMLInputElement>(null)
  const list = useRef<HTMLDivElement>(null)
  const traced = useRef<string | null>(null)
  const listId = useId()
  const { region, announce } = useAnnouncer()
  /** Find is showing. */
  const [finding, setFinding] = useState(false)
  const [popup, setPopup] = useState<Popup>(null)
  /** A popup over something on a card is showing (Previews). */
  const [previewing, setPreviewing] = useState(false)
  /** `@`'s suggestions are showing in the prompt. */
  const [suggesting, setSuggesting] = useState(false)
  // A person's card is a popup like any other: it closes with the rest, and while it's open the
  // island takes every click.
  const showPerson = useCallback((key: string) => {
    setPerson(key)
    setPopup('person')
  }, [])
  /** The card being snoozed (its menu, or Custom snooze), and when that started. */
  const [snoozing, setSnoozing] = useState<{ key: string; at: number } | null>(null)
  /** Developer mode: the card whose feedback is open. */
  const [feedbackFor, setFeedbackFor] = useState<string | null>(null)
  /** Developer mode: how much feedback each card has had. */
  const feedbackCounts = useMemo(() => {
    const counts: Record<string, number> = {}
    for (const f of dev.feedback) counts[f.card] = (counts[f.card] ?? 0) + 1
    return counts
  }, [dev.feedback])
  const active = props.active ?? true
  const [wasActive, setWasActive] = useState(active)
  if (active !== wasActive) {
    setWasActive(active)
    if (!active) setPopup(null)
  }
  // Pico put away, or another app in front: what's open over the inbox closes, as a menu does.
  useEffect(() => {
    const close = () => setPopup(null)
    window.addEventListener('blur', close)
    return () => window.removeEventListener('blur', close)
  }, [])
  const { onPopup, onTyping } = props
  useEffect(() => onPopup?.(popup !== null || previewing || suggesting), [onPopup, popup, previewing, suggesting])
  useEffect(() => onTyping?.(typed), [onTyping, typed])
  useEffect(() => record('popup', { popup }), [record, popup])
  const setLens = useCallback((lens: Partial<Lens>) => dispatch({ type: 'lens', lens }), [])
  const { lens } = state
  useEffect(() => record('lens', { ...lens, find: lens.find.length }), [record, lens])
  useEffect(() => storeLens(lens), [lens])
  const showFind = () => {
    setFinding(true)
    find.current?.focus()
  }
  const closeFind = () => {
    setFinding(false)
    setLens({ find: '' })
    prompt.current?.focus()
  }
  useLayoutEffect(() => {
    if (finding) find.current?.focus()
  }, [finding])

  useEffect(
    () =>
      api.follow((m) => {
        const action: Action =
          m.kind === 'loaded'
            ? { type: 'loaded', view: m.view }
            : m.kind === 'patch'
              ? { type: 'patch', patch: m.patch }
              : { type: 'away', why: m.why }
        dispatch(action)
      }),
    [api],
  )
  useEffect(() => api.onShown(() => prompt.current?.focus()), [api])
  // The row picked stays in sight as ↑ and ↓ move past the edge of the list: a card's first row,
  // so a card opens where it is, the list never moving under it.
  useLayoutEffect(() => {
    if (state.selected === null) return
    const picked = list.current?.querySelector('.selected')
    ;(picked?.querySelector(':scope > .card-top') ?? picked)?.scrollIntoView({ block: 'nearest' })
  }, [state.selected])
  // For measuring (PICO_TRACE_FILE): how long after the hub kept a request its row was drawn. The
  // second frame starts once the first, with the row, has been drawn.
  const newest = state.view.requests[0]
  useEffect(() => {
    if (!state.loaded) return
    if (traced.current === null) {
      traced.current = newest?.key ?? ''
      return
    }
    if (!newest || traced.current === newest.key) return
    traced.current = newest.key
    requestAnimationFrame(() => requestAnimationFrame(() => api.trace(Date.now() - newest.at)))
  }, [api, newest, state.loaded])

  // A card arriving is said as it comes (those there when the inbox loaded aren't).
  const seen = useRef<Set<string> | null>(null)
  const { cards } = state.view
  useEffect(() => {
    if (!state.loaded) return
    const arrived = seen.current ? cards.filter((c) => !seen.current?.has(c.key) && isNew(c)) : []
    seen.current = new Set(cards.map((c) => c.key))
    if (arrived.length === 1) announce(arrivalSpoken(t, arrived[0]))
    else if (arrived.length > 1) announce(t.spoken.arrivedMany(arrived.length))
  }, [announce, cards, state.loaded, t])
  // What's left as you find or filter, once you pause.
  const shown = useMemo(() => ids(state), [state])
  const lensKey = JSON.stringify(lens)
  const lensWas = useRef(lensKey)
  // Said as it is when the pause ends, whatever arrived meanwhile.
  const sayShown = useEffectEvent(() => announce(t.spoken.shown(shown.length)))
  useEffect(() => {
    if (lensKey === lensWas.current) return
    lensWas.current = lensKey
    const timer = setTimeout(sayShown, 600)
    return () => clearTimeout(timer)
  }, [lensKey])

  /** Send what's in the prompt: shown at once, sent once its files are with the hub. */
  const send = (draft: Draft) => {
    const pending = state.nextPending
    const at = Date.now()
    dispatch({ type: 'send', text: draft.text, files: draft.uploads.map((id) => attaching(id)?.name ?? id), at })
    record('send', { chars: draft.text.length, files: draft.uploads.length, mentions: draft.about.length })
    tick()
    // If it's still not confirmed by then, the row says so.
    window.clearTimeout(slow.current)
    slow.current = window.setTimeout(tick, SLOW_MS + 50)
    void (async () => {
      const files = await settled(draft.uploads)
      const failed = files.find((f) => !f.file)
      const result = failed
        ? {
            error: {
              code: 'store',
              message: t.prompt.notAttached(failed.name, failed.error ? whyOf(t, failed.error) : ''),
            } as Problem,
          }
        : await api.say(
            draft.text,
            files.flatMap((f) => f.file ?? []),
            draft.about,
          )
      dispatch({ type: 'sent', pending, result })
      announce('error' in result ? t.spoken.couldntSend(whyOf(t, result.error)) : t.spoken.sent)
    })()
  }

  // What the rows call: the same functions from one render to the next, so a row is drawn again
  // only when what it shows changes (typing in the prompt draws none of them).
  const problem = useCallback(
    (key: string, why: string | null) =>
      setProblems((all) => {
        // Nothing to clear: the same object, so no row is drawn again.
        if (why === null && !Object.hasOwn(all, key)) return all
        const next = { ...all }
        if (why === null) delete next[key]
        else next[key] = why
        return next
      }),
    [],
  )
  const open = useCallback(
    (card: Card) => {
      record('card.open', { card: card.key, new: isNew(card) })
      dispatch({ type: 'open', key: card.key })
      if (isNew(card)) api.openCard(card.key)
    },
    [api, record],
  )
  const toggle = useCallback(
    (card: Card) => {
      record('card.click', { card: card.key, new: isNew(card) })
      dispatch({ type: 'toggle', key: card.key })
      if (isNew(card)) api.openCard(card.key)
      prompt.current?.focus()
    },
    [api, record],
  )
  /** Something asked of the hub for `card` (`asked`): logged as `event`, why it didn't take shown
   * on the card, and said (`done`, or `failed` why). */
  const act = useCallback(
    (
      card: Card,
      event: string,
      data: Record<string, unknown>,
      asked: Promise<Problem | null>,
      done: string,
      failed: (why: string) => string,
    ) => {
      problem(card.key, null)
      void asked.then((why) => {
        record(event, { card: card.key, ...data, problem: why })
        const reason = why && whyOf(t, why)
        problem(card.key, reason)
        announce(reason === null ? done : failed(reason))
      })
    },
    [announce, problem, record, t],
  )
  const answer = useCallback(
    (card: Card, a: Answer) =>
      act(
        card,
        'card.answer',
        { answer: a },
        api.answer(card.key, a),
        t.spoken.answered(said(t, card, a)),
        t.spoken.couldntAnswer,
      ),
    [act, api, t],
  )
  const undo = useCallback(
    (card: Card) => act(card, 'card.undo', {}, api.undo(card.key), t.spoken.undone(card.title), t.spoken.couldntUndo),
    [act, api, t],
  )
  /** The snooze menu, for card `key`. */
  const openSnooze = (key: string) => {
    setSnoozing({ key, at: Date.now() })
    setPopup('snooze')
  }
  const snooze = (card: Card, until: number | null) => {
    setPopup(null)
    act(
      card,
      'card.snooze',
      { until },
      api.snooze(card.key, until),
      until === null
        ? t.snooze.spoken.snoozedSomeday(card.title)
        : t.snooze.spoken.snoozed(card.title, whenText(t, until, new Date())),
      t.snooze.spoken.couldnt,
    )
  }
  const unsnooze = (card: Card) => {
    setPopup(null)
    act(
      card,
      'card.unsnooze',
      {},
      api.unsnooze(card.key),
      t.snooze.spoken.unsnoozed(card.title),
      t.snooze.spoken.couldntUnsnooze,
    )
  }
  const snoozed = snoozing && state.view.cards.find((c) => c.key === snoozing.key && c.state !== 'held')
  // The card went (answered elsewhere, closed) while its menu or Custom snooze was open: they go too.
  if ((popup === 'snooze' || popup === 'custom') && !snoozed) setPopup(null)
  if (popup === 'person' && !shownPerson) setPopup(null)
  if (popup === 'feedback' && (!dev.on || !state.view.cards.some((c) => c.key === feedbackFor))) setPopup(null)

  const onKey = (e: KeyboardEvent<HTMLDivElement>) =>
    inboxKey(e, {
      state,
      typed,
      composer: composer.current,
      finding,
      shown: shown.length,
      find: find.current,
      prompt: prompt.current,
      t,
      dispatch,
      setPopup,
      showFind,
      closeFind,
      setLens,
      clearPrompt: () => composer.current?.clear(),
      openSnooze,
      answer,
      undo,
      open,
      dismiss: props.onDismiss,
    })

  return (
    <PreviewsOn value>
      <PeopleContext value={showPerson}>
        <div
          className="inbox"
          onKeyDownCapture={onKey}
          // Files dropped anywhere on Pico are attached to what you'll say.
          onDragOver={(e) => {
            if (e.dataTransfer.types.includes('Files')) e.preventDefault()
          }}
          onDrop={(e) => {
            const files = [...e.dataTransfer.files]
            if (e.defaultPrevented || files.length === 0) return
            e.preventDefault()
            void uploadsOf(api, files).then((u) => {
              composer.current?.attach(u)
              composer.current?.focus()
            })
          }}
        >
          <h1 className="sr-only">{t.inbox.heading}</h1>
          {region}
          <div className="prompt-row">
            <Composer
              ref={composer}
              field={prompt}
              entities={entities}
              label={t.inbox.prompt}
              placeholder={t.inbox.placeholder}
              controls={listId}
              activeDescendant={state.selected === null ? undefined : `${listId}-${state.selected}`}
              onTyped={setTyped}
              onSend={send}
              onSuggesting={setSuggesting}
            />
            <Tools composer={composer} announce={announce} />
            <LensButtons
              lens={lens}
              set={setLens}
              popup={popup}
              onPopup={setPopup}
              prompt={prompt}
              cards={props.cards}
            />
            {/* Settings, a click away where there may be no Dock or menu bar icon to reach it by. */}
            {props.onSettings && (
              <button
                type="button"
                className="icon settings-button"
                data-testid="open-settings"
                aria-label={t.inbox.settings}
                title={t.withKeys(t.inbox.settings, '⌘,')}
                onClick={props.onSettings}
              >
                <Gear size={15} />
              </button>
            )}
          </div>
          <div className="divider" />
          {(finding || lens.types.length > 0 || lens.levels.length > 0) && (
            <div className="lens-bar">
              {finding && (
                <FindBar value={lens.find} onChange={(find) => setLens({ find })} onClose={closeFind} field={find} />
              )}
              <FilterChips
                lens={lens}
                set={setLens}
                onAdd={() => setPopup('filter')}
                prompt={prompt}
                cards={props.cards}
              />
            </div>
          )}
          {props.notice && (
            <div className="notice" role="alert">
              {props.notice}
            </div>
          )}
          {state.away && (
            <div className="away" role="status">
              {t.inbox.away(whyOf(t, state.away))}
            </div>
          )}
          <div ref={list} className="requests" data-testid="requests" data-scrollbar={scrollbar || undefined}>
            <Rows
              listId={listId}
              state={state}
              look={props.cards}
              entities={entities}
              now={now}
              problems={problems}
              developer={dev.on}
              feedback={feedbackCounts}
              onToggle={toggle}
              onAnswer={answer}
              onUndo={undo}
            />
          </div>
          {dev.on && (
            <FeedbackPopup
              open={popup === 'feedback'}
              cardKey={feedbackFor}
              now={now}
              onOpenChange={(open, key) => {
                if (open && key) {
                  setFeedbackFor(key)
                  setPopup('feedback')
                } else if (!open) setPopup((p) => (p === 'feedback' ? null : p))
              }}
              onSaved={() => {
                setPopup(null)
                announce(t.developer.saved)
              }}
              prompt={prompt}
            />
          )}
          <SnoozeMenu
            open={popup === 'snooze'}
            card={snoozed ?? null}
            at={snoozing?.at ?? 0}
            options={props.snooze}
            onOpenChange={(open, key) => {
              if (open && key) openSnooze(key)
              // Closed by what was picked in it, perhaps Custom… (which is open now).
              else if (!open) setPopup((p) => (p === 'snooze' ? null : p))
            }}
            onSnooze={snooze}
            onUnsnooze={unsnooze}
            onCustom={() => setPopup('custom')}
            prompt={prompt}
          />
          {snoozing && (
            <CustomSnooze
              key={snoozing.at}
              open={popup === 'custom'}
              card={snoozed ?? null}
              at={snoozing.at}
              onOpenChange={(open) => {
                if (!open) setPopup((p) => (p === 'custom' ? null : p))
              }}
              onSnooze={snooze}
              prompt={prompt}
              onEditOptions={() => {
                setPopup(null)
                api.openSettings('inbox', 'snooze')
              }}
            />
          )}
          <Previews
            entities={entities}
            messages={messages}
            cards={state.view.cards}
            now={now}
            onPerson={showPerson}
            onOpenChange={setPreviewing}
          />
          <PersonDialog
            person={popup === 'person' ? (shownPerson ?? null) : null}
            cards={personCards}
            now={now}
            onClose={() => setPopup((p) => (p === 'person' ? null : p))}
            onOpenCard={(key) => {
              setPopup(null)
              const card = state.view.cards.find((c) => c.key === key)
              if (card) open(card)
            }}
            finalFocus={prompt}
          />
        </div>
      </PeopleContext>
    </PreviewsOn>
  )
}
