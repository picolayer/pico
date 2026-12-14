// The prompt's buttons: attach files (a file picker), a screenshot, a screen recording (macOS's
// own tool, part of the screen or a window; it's attached when you're done), and dictate.
//
// Dictation is macOS's own, or one installed in Pico (Settings → Inbox → Dictation; main/
// dictation.ts says how to add one): then the button records what you say until it's clicked again
// (Esc drops it), and what's said goes in where the caret is.
//
// When one doesn't work (macOS doesn't let Pico see the screen or hear you, a dictation failed),
// it says so under the buttons, with a way to System Settings when that's where it's allowed.

import { Camera, LoaderCircle, Mic, Paperclip, Square, Video, X } from 'lucide-react'
import { type RefObject, useEffect, useRef, useState } from 'react'
import type { Captured, Privacy, Upload } from '../../../shared/api'
import { useApi } from '../../api'
import { useT } from '../../i18n'
import { useAppSettings } from '../../settings-context'
import type { ComposerHandle } from './Composer'

/** Why a button didn't work, shown under it until it's closed or a button is used again; with
 * where in System Settings to allow what macOS didn't. */
interface Notice {
  text: string
  privacy?: Privacy
}

export function Tools(props: { composer: RefObject<ComposerHandle | null> }) {
  const api = useApi()
  const t = useT()
  const [notice, setNotice] = useState<Notice | null>(null)
  const attach = (uploads: Upload[]) => {
    props.composer.current?.attach(uploads)
    props.composer.current?.focus()
  }
  const take = (kind: 'screenshot' | 'recording') => {
    setNotice(null)
    void api.capture(kind).then((taken: Captured) => {
      if (taken && 'path' in taken) attach([{ path: taken.path }])
      else if (taken) setNotice({ text: t.prompt.noScreen, privacy: 'screen' })
    })
  }
  const keep = { onMouseDown: (e: { preventDefault: () => void }) => e.preventDefault() }
  return (
    <div className="prompt-tools">
      {notice && <PromptNotice notice={notice} onClose={() => setNotice(null)} />}
      <button
        type="button"
        className="icon"
        data-testid="attach"
        aria-label={t.prompt.attach}
        title={t.prompt.attach}
        {...keep}
        onClick={() => {
          setNotice(null)
          void api.pickFiles().then((paths) => attach(paths.map((path) => ({ path }))))
        }}
      >
        <Paperclip size={15} />
      </button>
      <button
        type="button"
        className="icon"
        data-testid="screenshot"
        aria-label={t.prompt.screenshot}
        title={t.prompt.screenshot}
        {...keep}
        onClick={() => take('screenshot')}
      >
        <Camera size={15} />
      </button>
      <button
        type="button"
        className="icon"
        data-testid="record"
        aria-label={t.prompt.record}
        title={t.prompt.record}
        {...keep}
        onClick={() => take('recording')}
      >
        <Video size={15} />
      </button>
      <Dictate composer={props.composer} notify={setNotice} />
    </div>
  )
}

function PromptNotice(props: { notice: Notice; onClose: () => void }) {
  const api = useApi()
  const t = useT()
  const { privacy } = props.notice
  return (
    <div className="prompt-notice" role="status" data-testid="prompt-notice">
      <span dir="auto">{props.notice.text}</span>
      {privacy && (
        <button type="button" className="link" data-testid="open-privacy" onClick={() => api.openPrivacy(privacy)}>
          {t.prompt.openSettings}
        </button>
      )}
      <button type="button" className="icon" aria-label={t.prompt.close} title={t.prompt.close} onClick={props.onClose}>
        <X size={13} />
      </button>
    </div>
  )
}

/** 16 kHz, one channel: what speech models take. */
const RATE = 16_000

/** `audio` (as recorded) as a 16 kHz, mono, 16-bit WAV file. */
async function wav(audio: Blob): Promise<Uint8Array> {
  const context = new AudioContext()
  const decoded = await context.decodeAudioData(await audio.arrayBuffer()).finally(() => void context.close())
  const frames = Math.max(1, Math.ceil(decoded.duration * RATE))
  const offline = new OfflineAudioContext(1, frames, RATE)
  const source = offline.createBufferSource()
  source.buffer = decoded
  source.connect(offline.destination)
  source.start()
  const samples = (await offline.startRendering()).getChannelData(0)
  const out = new DataView(new ArrayBuffer(44 + samples.length * 2))
  const text = (at: number, s: string) => [...s].forEach((c, i) => out.setUint8(at + i, c.charCodeAt(0)))
  text(0, 'RIFF')
  out.setUint32(4, 36 + samples.length * 2, true)
  text(8, 'WAVE')
  text(12, 'fmt ')
  out.setUint32(16, 16, true)
  out.setUint16(20, 1, true)
  out.setUint16(22, 1, true)
  out.setUint32(24, RATE, true)
  out.setUint32(28, RATE * 2, true)
  out.setUint16(32, 2, true)
  out.setUint16(34, 16, true)
  text(36, 'data')
  out.setUint32(40, samples.length * 2, true)
  samples.forEach((s, i) => out.setInt16(44 + i * 2, Math.max(-1, Math.min(1, s)) * 0x7fff, true))
  return new Uint8Array(out.buffer)
}

function Dictate(props: { composer: RefObject<ComposerHandle | null>; notify: (n: Notice | null) => void }) {
  const api = useApi()
  const t = useT()
  const { notify } = props
  const dictator = useAppSettings()?.config.inbox.dictation ?? 'macos'
  const [state, setState] = useState<'idle' | 'listening' | 'writing'>('idle')
  const recorder = useRef<MediaRecorder | null>(null)
  /** Esc: what was recorded is dropped. */
  const dropped = useRef(false)
  useEffect(() => {
    if (state !== 'listening') return
    const esc = (e: KeyboardEvent) => {
      if (e.key !== 'Escape') return
      e.preventDefault()
      e.stopPropagation()
      dropped.current = true
      recorder.current?.stop()
    }
    window.addEventListener('keydown', esc, true)
    return () => window.removeEventListener('keydown', esc, true)
  }, [state])

  const start = async () => {
    notify(null)
    props.composer.current?.focus()
    if (dictator === 'macos') {
      api.startDictation()
      return
    }
    let stream: MediaStream
    try {
      stream = await navigator.mediaDevices.getUserMedia({ audio: true })
    } catch {
      notify({ text: t.prompt.noMicrophone, privacy: 'microphone' })
      return
    }
    const chunks: Blob[] = []
    const r = new MediaRecorder(stream)
    recorder.current = r
    dropped.current = false
    r.ondataavailable = (e) => chunks.push(e.data)
    r.onstop = async () => {
      for (const track of stream.getTracks()) track.stop()
      recorder.current = null
      if (dropped.current || chunks.length === 0) {
        setState('idle')
        return
      }
      setState('writing')
      try {
        const said = await api.transcribe(dictator, await wav(new Blob(chunks, { type: r.mimeType })))
        if ('text' in said) {
          if (said.text) props.composer.current?.insertText(said.text)
        } else notify({ text: t.prompt.couldntDictate(said.error) })
      } catch (e) {
        notify({ text: t.prompt.couldntDictate(e instanceof Error ? e.message : String(e)) })
      } finally {
        setState('idle')
        props.composer.current?.focus()
      }
    }
    r.start()
    setState('listening')
  }

  const label = state === 'listening' ? t.prompt.stopDictating : t.prompt.dictate
  return (
    <button
      type="button"
      className={`icon${state === 'listening' ? ' listening' : ''}`}
      data-testid="dictate"
      data-state={state}
      aria-label={label}
      aria-pressed={state === 'listening'}
      title={label}
      disabled={state === 'writing'}
      onMouseDown={(e) => e.preventDefault()}
      onClick={() => (state === 'listening' ? recorder.current?.stop() : void start())}
    >
      {state === 'listening' ? (
        <Square size={13} />
      ) : state === 'writing' ? (
        <LoaderCircle size={15} className="spin" />
      ) : (
        <Mic size={15} />
      )}
    </button>
  )
}
