// Text that may be long: whole, or (past a few KB, kept by the hub as a file) its start, then a
// way to the rest, fetched from the hub when asked for. Someone else's words are only ever text.

import { useState } from 'react'
import { whyOf } from '../../shared/panel'
import { type Text, preview } from '../../shared/protocol'
import { useApi } from '../api'
import { useT } from '../i18n'

export function LongText(props: { text: Text }) {
  const { text } = props
  const api = useApi()
  const t = useT()
  // The rest, once fetched: kept with the text it's of, so another text never shows it.
  const [rest, setRest] = useState<{ hash: string; text: string } | null>(null)
  const [problem, setProblem] = useState<string | null>(null)
  const [asking, setAsking] = useState(false)
  if (typeof text === 'string') return text
  if (rest?.hash === text.hash) return rest.text
  const ask = () => {
    if (asking) return
    setAsking(true)
    const hash = text.hash
    void api.fullText(hash).then((got) => {
      setAsking(false)
      if ('error' in got) setProblem(t.about.couldntShowAll(whyOf(t, got.error)))
      else setRest({ hash, text: got.text })
    })
  }
  return (
    <>
      {preview(text)}…{' '}
      <button
        type="button"
        className="link"
        data-testid="show-all"
        tabIndex={-1}
        onMouseDown={(e) => e.preventDefault()}
        onClick={(e) => {
          e.stopPropagation()
          ask()
        }}
      >
        {t.about.showAll}
      </button>
      {problem && <span className="dim"> {problem}</span>}
    </>
  )
}
