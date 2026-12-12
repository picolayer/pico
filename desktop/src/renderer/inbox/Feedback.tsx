// Developer mode's feedback on a card: a button beside Snooze (under the pointer), and one popup
// for every card: what was left on it before, and a comment to leave (⌘Return keeps it). Kept with
// the card as it was, apart from what Pico's lead reads (main/feedback.ts).

import { type RefObject, memo, useLayoutEffect, useRef, useState } from 'react'
import { Command, CornerDownLeft, MessageSquarePlus } from 'lucide-react'
import { ago } from '../../shared/time'
import { Button } from '@/components/ui/button'
import { Popover, PopoverContent, PopoverTitle, PopoverTrigger, createPopoverHandle } from '@/components/ui/popover'
import { useApi } from '../api'
import { useDeveloper } from '../developer'
import { useT } from '../i18n'

/** The popup every card's button opens, telling it which card (by key). */
const feedbackHandle = createPopoverHandle<string>()

const feedbackTriggerId = (key: string) => `feedback-${key}`

/** A card's button (the pointer's: the keyboard's way is the card's id, in a screenshot). */
export const FeedbackButton = memo(function FeedbackButton(props: { cardKey: string }) {
  const t = useT()
  return (
    <PopoverTrigger<string>
      handle={feedbackHandle}
      id={feedbackTriggerId(props.cardKey)}
      data-card={props.cardKey}
      className="feedback-button"
      data-testid="feedback"
      tabIndex={-1}
      aria-hidden
      title={t.developer.feedback}
      onMouseDown={(e) => e.preventDefault()}
      onClick={(e) => e.stopPropagation()}
    >
      <MessageSquarePlus size={14} />
    </PopoverTrigger>
  )
})

export function FeedbackPopup(props: {
  open: boolean
  cardKey: string | null
  now: number
  onOpenChange: (open: boolean, key: string | null) => void
  /** Kept: say so. */
  onSaved: () => void
  prompt: RefObject<HTMLInputElement | null>
}) {
  const t = useT()
  const api = useApi()
  const dev = useDeveloper()
  const field = useRef<HTMLTextAreaElement>(null)
  const [text, setText] = useState('')
  const [problem, setProblem] = useState<string | null>(null)
  const [saving, setSaving] = useState(false)
  // The card the popup is for now: a save that comes back for another is said nowhere.
  const current = useRef(props.cardKey)
  useLayoutEffect(() => {
    current.current = props.cardKey
  })
  // Another card's: a comment of its own.
  const [forKey, setForKey] = useState(props.cardKey)
  if (props.cardKey !== forKey) {
    setForKey(props.cardKey)
    setText('')
    setProblem(null)
  }
  const key = props.cardKey
  const earlier = dev.feedback.filter((f) => f.card === key)
  const save = () => {
    if (!key || !text.trim() || saving) return
    setSaving(true)
    void api.addFeedback(key, text).then((why) => {
      setSaving(false)
      if (current.current !== key) return
      setProblem(why)
      if (why === null) {
        setText('')
        props.onSaved()
      }
    })
  }
  return (
    <Popover<string>
      handle={feedbackHandle}
      open={props.open && key !== null}
      triggerId={key && feedbackTriggerId(key)}
      onOpenChange={(open, details) =>
        props.onOpenChange(open, (details.trigger as HTMLElement | undefined)?.dataset.card ?? null)
      }
    >
      <PopoverContent
        align="end"
        // Under its button whatever its size: a longer comment fills the room there, never flips it.
        collisionAvoidance={{ side: 'none', align: 'shift', fallbackAxisSide: 'none' }}
        className="feedback-popup w-80"
        data-testid="feedback-popup"
        initialFocus={field}
        finalFocus={props.prompt}
      >
        <PopoverTitle className="feedback-title">
          {t.developer.feedback}
          <code className="dev-id" translate="no">
            {key}
          </code>
        </PopoverTitle>
        {earlier.length > 0 && (
          <ul className="feedback-earlier" aria-label={t.developer.earlier} data-testid="feedback-earlier">
            {earlier.map((f) => (
              <li key={f.id}>
                <span className="when">{ago(t, Date.parse(f.at), props.now)}</span>
                <span dir="auto">{f.comment}</span>
              </li>
            ))}
          </ul>
        )}
        <textarea
          ref={field}
          className="feedback-comment"
          data-testid="feedback-comment"
          aria-label={t.developer.comment}
          placeholder={t.developer.placeholder}
          rows={4}
          dir="auto"
          value={text}
          onChange={(e) => setText(e.target.value)}
          onKeyDown={(e) => {
            if (e.key === 'Enter' && e.metaKey) {
              e.preventDefault()
              save()
            }
          }}
        />
        {problem && (
          <p className="card-problem" role="alert">
            {problem}
          </p>
        )}
        <div className="feedback-actions">
          <Button variant="ghost" size="sm" onClick={() => props.onOpenChange(false, null)}>
            {t.developer.cancel}
          </Button>
          <Button size="sm" data-testid="feedback-save" disabled={!text.trim()} onClick={save}>
            {t.developer.save}
            {/* Both drawn, so they centre alike: ⌘ as text sits on the baseline, above the ↵. */}
            <kbd>
              <Command size={10} />
              <CornerDownLeft size={11} />
            </kbd>
          </Button>
        </div>
      </PopoverContent>
    </Popover>
  )
}
