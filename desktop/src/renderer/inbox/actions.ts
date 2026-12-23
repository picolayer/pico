// What the inbox does: sending what you said (and trying it again), stopping work, and acting on
// cards (opening, answering, taking an answer back), each logged in developer mode, said to a screen reader, and why it didn't take
// shown on the card.

import { type Dispatch, type RefObject, useCallback, useEffect, useRef, useState } from 'react'
import { AGENT_NAMES, type Agent } from '../../shared/agents'
import { type Action, SLOW_MS, whyOf } from '../../shared/panel'
import { type Answer, type Card, type Problem, type Request, type Task, isNew } from '../../shared/protocol'
import { said } from '../../shared/spoken'
import { useApi } from '../api'
import { tick } from '../clock'
import { useDeveloper } from '../developer'
import { useT } from '../i18n'
import type { Draft } from './composer/Composer'
import { attaching, settled } from './composer/uploads'

/** Acting on cards: the same functions from one render to the next. */
export function useCardActions(props: {
  dispatch: Dispatch<Action>
  announce: (said: string) => void
  /** Where the keyboard goes back to after a click on a card. */
  prompt: RefObject<HTMLElement | null>
}) {
  const api = useApi()
  const t = useT()
  const { record } = useDeveloper()
  const { dispatch, announce, prompt } = props
  /** Why the last thing done with a card didn't take, by its key. */
  const [problems, setProblems] = useState<Record<string, string>>({})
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
    [api, dispatch, record],
  )
  const toggle = useCallback(
    (card: Card) => {
      record('card.click', { card: card.key, new: isNew(card) })
      dispatch({ type: 'toggle', key: card.key })
      if (isNew(card)) api.openCard(card.key)
      prompt.current?.focus()
    },
    [api, dispatch, prompt, record],
  )
  /** Something asked of the hub for a row (`asked`): logged as `event`, why it didn't take shown
   * on the row, and said (`done`, or `failed` why). */
  const act = useCallback(
    (
      row: { key: string },
      event: string,
      data: Record<string, unknown>,
      asked: Promise<Problem | null>,
      done: string,
      failed: (why: string) => string,
    ) => {
      problem(row.key, null)
      void asked.then((why) => {
        record(event, { card: row.key, ...data, problem: why })
        const reason = why && whyOf(t, why)
        problem(row.key, reason)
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
  const retry = useCallback(
    (request: Request) =>
      act(request, 'request.retry', {}, api.retry(request.key), t.work.spoken.again, t.work.spoken.couldntRetry),
    [act, api, t],
  )
  /** Stop `task`, under what you said at `key`. */
  const stop = useCallback(
    (key: string, task: Task) =>
      act(
        { key },
        'task.stop',
        { task: task.key },
        api.stopTask(task.key),
        t.work.spoken.stopped(task.title),
        t.work.spoken.couldntStop,
      ),
    [act, api, t],
  )
  return { problems, open, toggle, act, answer, undo, retry, stop }
}

/** What you do about what waits for an agent: the same functions from one render to the next. `act`
 * is `useCardActions`'. */
export function useAgentActions(act: ReturnType<typeof useCardActions>['act']) {
  const api = useApi()
  const { spoken: said, signingIn } = useT().agents
  const resume = useCallback(
    ({ id }: Agent) =>
      act({ key: `agent:${id}` }, 'agent.resume', {}, api.resume(id), said.resumed, said.couldntResume),
    [act, api, said],
  )
  const signIn = useCallback(
    ({ id }: Agent) =>
      act({ key: `agent:${id}` }, 'agent.sign-in', {}, api.signIn(id), signingIn(AGENT_NAMES[id]), said.couldntSignIn),
    [act, api, said, signingIn],
  )
  const runNow = useCallback(
    (task: Task) => act(task, 'task.now', {}, api.runNow(task.key), said.running(task.title), said.couldntRun),
    [act, api, said],
  )
  return { resume, signIn, runNow }
}

/** Sending what's in the prompt: shown at once, sent once its files are with the hub. */
export function useSend(props: {
  /** The id the next send will have (the state's). */
  nextPending: number
  /** How long you wrote it, in ms. */
  wrote: () => number
  dispatch: Dispatch<Action>
  announce: (said: string) => void
}) {
  const api = useApi()
  const t = useT()
  const { record } = useDeveloper()
  const { nextPending, wrote, dispatch, announce } = props
  /** When to say a send is slow. */
  const slow = useRef<number | undefined>(undefined)
  useEffect(() => () => window.clearTimeout(slow.current), [])
  const send = (draft: Draft) => {
    const pending = nextPending
    const at = Date.now()
    const wroteMs = wrote()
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
              // Not a hub code: its message, already in Pico's language, is what's said.
              code: 'not_attached',
              message: t.prompt.notAttached(failed.name, failed.error ? whyOf(t, failed.error) : ''),
            } as Problem,
          }
        : await api.say(
            draft.text,
            files.flatMap((f) => f.file ?? []),
            draft.about,
            wroteMs,
          )
      dispatch({ type: 'sent', pending, result })
      announce('error' in result ? t.spoken.couldntSend(whyOf(t, result.error)) : t.spoken.sent)
    })()
  }
  return send
}
