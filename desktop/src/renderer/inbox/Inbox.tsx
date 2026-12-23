// The inbox, as every view shows it: the prompt, with how you're looking at the inbox beside it
// (unread only, filters, display options) and what you're finding below it; then the cards, most
// urgent first, and what you've told Pico, newest first (or as the display options order and
// group them).
//
// Keys, with the cursor in the prompt: Return sends what you typed. ↑ and ↓ pick a row (typed or
// not). With nothing typed, → or Return opens the card picked, Return again takes its suggestion (a note's
// Done), ⌘1–⌘9 take any of its options, ← closes it, and ⌘Z takes back the last answer while it's
// held. On something you said, Return tries again what couldn't be done, or opens the card its work
// has up, and ⌘. stops its work. ⌘S snoozes the card picked (Snooze.tsx). ⌘F finds, ⇧⌘F adds a filter, ⌘G shows the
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
import { type Action, type Lens, ids, initial, reduce, whyOf } from '../../shared/panel'
import { type Card, isNew, preview } from '../../shared/protocol'
import { type SnoozeOption, whenText } from '../../shared/snooze'
import { arrivalSpoken } from '../../shared/spoken'
import { useApi } from '../api'
import { useDeveloper } from '../developer'
import { useT } from '../i18n'
import { useAnnouncer } from './Announcer'
import { CustomSnooze } from './CustomSnooze'
import { FeedbackPopup } from './Feedback'
import { FilterChips, FindBar, LensButtons, type Popup, storeLens, storedLens } from './Lens'
import { Gauge } from './Gauge'
import { Holdups } from './Holdups'
import { useAttention } from './attention'
import { inboxKey, isWriting } from './keys'
import { Rows } from './Rows'
import { PeopleContext, PersonDialog } from './People'
import { PreviewsOn } from './Preview'
import { Previews } from './Previews'
import { Composer, type ComposerHandle, uploadsOf } from './composer/Composer'
import { Tools } from './composer/Tools'
import { SnoozeMenu } from './Snooze'
import { useAgentActions, useCardActions, useSend } from './actions'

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
  const prompt = useRef<HTMLDivElement>(null)
  const composer = useRef<ComposerHandle>(null)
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
  const { problems, open, toggle, act, answer, undo, retry, stop } = useCardActions({ dispatch, announce, prompt })
  const { resume, signIn, runNow } = useAgentActions(act)
  const active = props.active ?? true
  const clock = useAttention(active ? state.open : null)
  const wrote = () => clock.wrote()
  const send = useSend({ nextPending: state.nextPending, wrote, dispatch, announce })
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
  // What Pico says back is said as it comes, to what you said last.
  const answered = useRef<string | null>(null)
  const last = state.view.requests[0]
  const replied = last?.handling?.type === 'handled' && last.handling.reply ? last : null
  useEffect(() => {
    if (!state.loaded) return
    const first = answered.current === null
    const isNewReply = replied !== null && answered.current !== replied.key
    answered.current = replied?.key ?? answered.current ?? ''
    if (!first && isNewReply && replied.handling?.type === 'handled')
      announce(t.work.spoken.replied(preview(replied.handling.reply ?? '')))
  }, [announce, replied, state.loaded, t])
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

  const onKey = (e: KeyboardEvent<HTMLDivElement>) => {
    if (isWriting(e, prompt.current)) clock.typed()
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
      retry,
      stop,
      dismiss: props.onDismiss,
    })
  }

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
            void uploadsOf(api, files, t).then((u) => {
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
            <Tools composer={composer} />
            <LensButtons
              lens={lens}
              set={setLens}
              popup={popup}
              onPopup={setPopup}
              prompt={prompt}
              cards={props.cards}
            />
            <Gauge agents={state.view.agents} settings={state.view.settings} />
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
          <div ref={list} className="requests" data-testid="requests">
            <Rows
              listId={listId}
              scroller={list}
              state={state}
              look={props.cards}
              entities={entities}
              problems={problems}
              developer={dev.on}
              feedback={feedbackCounts}
              onToggle={toggle}
              onAnswer={answer}
              onUndo={undo}
              onOpen={open}
              onRetry={retry}
              onStop={stop}
              onRunNow={runNow}
            />
          </div>
          <Holdups
            agents={state.view.agents}
            settings={state.view.settings}
            requests={state.view.requests}
            tasks={state.view.tasks}
            problems={problems}
            onResume={resume}
            onSignIn={signIn}
            onRunNow={runNow}
          />
          {dev.on && (
            <FeedbackPopup
              open={popup === 'feedback'}
              cardKey={feedbackFor}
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
            onPerson={showPerson}
            onOpenChange={setPreviewing}
          />
          <PersonDialog
            person={popup === 'person' ? (shownPerson ?? null) : null}
            cards={personCards}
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
