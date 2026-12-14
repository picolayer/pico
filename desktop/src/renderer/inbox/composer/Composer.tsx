// The prompt: what you tell Pico, over as many lines as it takes (⇧Return starts another; Return
// sends), with chips in its text for who you @-mention, files you attach and links you paste
// (nodes.tsx). Files come by the prompt's buttons (Tools.tsx), dropped on Pico, pasted, or found
// with `@` and their name (Suggest.tsx); a long paste (20 lines, or 2,000 characters) goes along as a
// text file rather than into what you say. Each file goes to the hub as it's attached.
//
// Its caret is drawn by Pico, 2 points wide (Prompt.tsx says why), where the selection is.

import { LexicalComposer } from '@lexical/react/LexicalComposer'
import { useLexicalComposerContext } from '@lexical/react/LexicalComposerContext'
import { ContentEditable } from '@lexical/react/LexicalContentEditable'
import { LexicalErrorBoundary } from '@lexical/react/LexicalErrorBoundary'
import { AutoFocusPlugin } from '@lexical/react/LexicalAutoFocusPlugin'
import { HistoryPlugin } from '@lexical/react/LexicalHistoryPlugin'
import { PlainTextPlugin } from '@lexical/react/LexicalPlainTextPlugin'
import { useDirection } from '@base-ui/react/direction-provider'
import { mergeRegister } from '@lexical/utils'
import {
  CLEAR_HISTORY_COMMAND,
  $createParagraphNode,
  $createTextNode,
  $getRoot,
  $getSelection,
  $insertNodes,
  $isElementNode,
  COMMAND_PRIORITY_HIGH,
  DRAGOVER_COMMAND,
  DROP_COMMAND,
  KEY_ENTER_COMMAND,
  type LexicalEditor,
  type LexicalNode,
  PASTE_COMMAND,
} from 'lexical'
import {
  type Ref,
  type RefObject,
  useCallback,
  useEffect,
  useEffectEvent,
  useImperativeHandle,
  useRef,
  useState,
} from 'react'
import type { Messages } from '../../../shared/i18n'
import { useT } from '../../i18n'
import type { PicoApi, Upload } from '../../../shared/api'
import { isLink } from '../../../shared/links'
import type { Entity } from '../../../shared/protocol'
import { useApi } from '../../api'
import { type At, Caret } from '../Prompt'
import { isLongPaste, pastedName } from './draft'
import {
  $createLinkNode,
  $createUploadNode,
  $isMentionNode,
  $isUploadNode,
  ChipWorld,
  LinkNode,
  MentionNode,
  UploadNode,
} from './nodes'
import { Suggest } from './Suggest'
import { attach, release } from './uploads'

/** What's in the prompt, as it's sent: its text (a mention as `@` and the name, a link as its
 * address), the files attached (by attachment id, uploads.ts) and who or what was mentioned. */
export interface Draft {
  text: string
  uploads: string[]
  about: string[]
}

/** What the inbox does with the prompt. */
export interface ComposerHandle {
  focus(): void
  clear(): void
  /** ↑ (`up`) or ↓ would leave the prompt's first or last line: the rows' turn. */
  atEdge(up: boolean): boolean
  /** `@`'s suggestions are showing: ↑, ↓, Return, Tab and Esc are theirs. */
  suggesting(): boolean
  /** Attach files where the caret is. */
  attach(uploads: Upload[]): void
  /** Put `text` in where the caret is (dictated). */
  insertText(text: string): void
}

/** Files dropped or pasted, as uploads: by path where they're on this Mac, else their bytes. */
export async function uploadsOf(api: PicoApi, files: File[], t: Messages): Promise<Upload[]> {
  return Promise.all(
    files.map(async (f): Promise<Upload> => {
      const path = api.pathOf(f)
      if (path) return { path }
      const type = f.type || 'application/octet-stream'
      const name =
        f.name || (type.startsWith('image/') ? t.prompt.pastedImage(type.slice(6).split('+')[0]) : t.prompt.pastedFile)
      return { name, type, bytes: new Uint8Array(await f.arrayBuffer()) }
    }),
  )
}

/** What's in the prompt now, as it would be sent. */
function $draft(): Draft {
  const about: string[] = []
  const uploads: string[] = []
  const text = (node: LexicalNode): string => {
    if ($isMentionNode(node)) {
      if (!about.includes(node.getEntity())) about.push(node.getEntity())
      return node.getTextContent()
    }
    if ($isUploadNode(node)) {
      uploads.push(node.getUpload())
      return ''
    }
    return $isElementNode(node) ? node.getChildren().map(text).join('') : node.getTextContent()
  }
  const lines = $getRoot().getChildren().map(text)
  return { text: lines.join('\n').trim(), uploads, about }
}

const THEME = { paragraph: 'prompt-line' }

export function Composer(props: {
  ref?: Ref<ComposerHandle>
  /** The field itself, for whatever gives it the keyboard back. */
  field?: RefObject<HTMLDivElement | null>
  entities: Map<string, Entity>
  label: string
  placeholder: string
  /** The list the prompt is a combo box over, and the row picked in it. */
  controls: string
  activeDescendant?: string
  /** Something's in it (text or a chip), or not any more. */
  onTyped: (typed: boolean) => void
  onSend: (draft: Draft) => void
  /** `@`'s suggestions showed, or went. */
  onSuggesting: (open: boolean) => void
}) {
  const [config] = useState(() => ({
    namespace: 'pico-prompt',
    nodes: [MentionNode, UploadNode, LinkNode],
    theme: THEME,
    onError: (e: Error) => {
      throw e
    },
  }))
  return (
    <ChipWorld value={props.entities}>
      <LexicalComposer initialConfig={config}>
        <Editor {...props} />
      </LexicalComposer>
    </ChipWorld>
  )
}

function Editor(props: Parameters<typeof Composer>[0]) {
  const [editor] = useLexicalComposerContext()
  const api = useApi()
  const box = useRef<HTMLDivElement>(null)
  const suggesting = useRef(false)
  /** Nothing in it: its placeholder shows (said to a screen reader by its label). */
  const [empty, setEmpty] = useState(true)
  const { onSuggesting } = props
  const t = useT()
  // The inbox's own, new each time it draws: read when called, never a reason to register again.
  const onSend = useEffectEvent(props.onSend)
  const onTyped = useEffectEvent(props.onTyped)
  /** What was attached in this draft, chips removed since included (undo could bring them back). */
  const attached = useRef(new Set<string>())
  /** The draft ends: empty, with nothing to undo back to, and what was attached to it let go. */
  const clear = useCallback(() => {
    editor.update(() => {
      const root = $getRoot()
      root.clear()
      const line = $createParagraphNode()
      root.append(line)
      line.select()
    })
    editor.dispatchCommand(CLEAR_HISTORY_COMMAND, undefined)
    release(attached.current)
    attached.current.clear()
  }, [editor])
  /** Put what `make` makes where the caret is (at the end, if the prompt has none). */
  const insert = useCallback(
    (make: () => LexicalNode[]) =>
      editor.update(() => {
        if (!$getSelection()) $getRoot().selectEnd()
        $insertNodes(make())
      }),
    [editor],
  )
  const attachHere = useCallback(
    (uploads: Upload[], text: string | null = null) => {
      if (uploads.length === 0) return
      const ids = uploads.map((u) => attach(api, u, text))
      for (const id of ids) attached.current.add(id)
      insert(() => ids.flatMap((id) => [$createUploadNode(id), $createTextNode(' ')]))
    },
    [api, insert],
  )

  useImperativeHandle(
    props.ref,
    () => ({
      focus: () => editor.getRootElement()?.focus(),
      clear,
      atEdge: (up) => atEdge(editor, up),
      suggesting: () => suggesting.current,
      attach: (uploads) => attachHere(uploads),
      insertText: (text) => insert(() => [$createTextNode(text)]),
    }),
    [editor, clear, attachHere, insert],
  )

  useEffect(
    () =>
      mergeRegister(
        // Return sends; ⇧Return starts a new line (the editor's own). With `@`'s suggestions
        // showing, Return takes the one picked.
        editor.registerCommand(
          KEY_ENTER_COMMAND,
          (e: KeyboardEvent | null) => {
            if (suggesting.current || e?.shiftKey || e?.isComposing) return false
            e?.preventDefault()
            const draft = editor.getEditorState().read($draft)
            if (draft.text === '' && draft.uploads.length === 0) return true
            onSend(draft)
            clear()
            return true
          },
          COMMAND_PRIORITY_HIGH,
        ),
        // Files pasted are attached; a link pasted is a chip; a long paste goes as a text file.
        editor.registerCommand(
          PASTE_COMMAND,
          (e: ClipboardEvent | InputEvent | KeyboardEvent) => {
            const data = 'clipboardData' in e ? e.clipboardData : null
            if (!data) return false
            const files = [...data.files]
            if (files.length > 0) {
              e.preventDefault()
              void uploadsOf(api, files, t).then((u) => attachHere(u))
              return true
            }
            const text = data.getData('text/plain')
            if (isLink(text)) {
              e.preventDefault()
              insert(() => [$createLinkNode(text.trim()), $createTextNode(' ')])
              return true
            }
            if (isLongPaste(text)) {
              e.preventDefault()
              attachHere([{ name: pastedName(t), type: 'text/plain', bytes: new TextEncoder().encode(text) }], text)
              return true
            }
            return false
          },
          COMMAND_PRIORITY_HIGH,
        ),
        editor.registerCommand(
          DRAGOVER_COMMAND,
          (e: DragEvent) => {
            if (!e.dataTransfer?.types.includes('Files')) return false
            e.preventDefault()
            return true
          },
          COMMAND_PRIORITY_HIGH,
        ),
        editor.registerCommand(
          DROP_COMMAND,
          (e: DragEvent) => {
            const files = [...(e.dataTransfer?.files ?? [])]
            if (files.length === 0) return false
            e.preventDefault()
            void uploadsOf(api, files, t).then((u) => attachHere(u))
            return true
          },
          COMMAND_PRIORITY_HIGH,
        ),
        editor.registerUpdateListener(({ editorState }) => {
          const d = editorState.read($draft)
          const typed = d.text !== '' || d.uploads.length > 0
          onTyped(typed)
          setEmpty(!typed && editorState.read(() => $getRoot().getTextContent() === ''))
        }),
      ),
    [editor, api, t, clear, insert, attachHere],
  )

  return (
    <div className="prompt-field" ref={box}>
      <PlainTextPlugin
        contentEditable={
          <ContentEditable
            ref={props.field}
            className="prompt"
            data-testid="prompt"
            role="combobox"
            aria-label={props.label}
            aria-expanded
            aria-autocomplete="none"
            aria-controls={props.controls}
            aria-activedescendant={props.activeDescendant}
            spellCheck
          />
        }
        ErrorBoundary={LexicalErrorBoundary}
      />
      {empty && (
        <div className="prompt-placeholder" aria-hidden>
          {props.placeholder}
        </div>
      )}
      <HistoryPlugin />
      <AutoFocusPlugin />
      <Suggest
        entities={props.entities}
        onAttach={attachHere}
        onOpenChange={(open) => {
          suggesting.current = open
          onSuggesting(open)
        }}
      />
      <EditorCaret box={box} />
    </div>
  )
}

/** Where the caret is on screen (collapsed, in the prompt with the keyboard), or null. */
function caretRect(editor: LexicalEditor): { x: number; top: number; height: number } | null {
  const root = editor.getRootElement()
  const sel = window.getSelection()
  if (!root || !sel || sel.rangeCount === 0 || !sel.isCollapsed || !root.contains(sel.anchorNode)) return null
  const range = sel.getRangeAt(0)
  const c = range.startContainer
  const element = c.nodeType === Node.ELEMENT_NODE ? (c as Element) : c.parentElement
  // An empty line starts where the language does (it has no letter to read its own way by).
  const line = element?.closest('.prompt-line')
  if (line && line.textContent === '' && root.matches(':dir(rtl)')) {
    const l = line.getBoundingClientRect()
    return { x: l.right, top: l.top, height: l.height }
  }
  const rects = range.getClientRects()
  if (rects.length > 0) {
    const r = rects[rects.length - 1]
    return { x: r.left, top: r.top, height: r.height }
  }
  // Beside a chip, or on an empty line: by what's before it, or else after it.
  if (c.nodeType !== Node.ELEMENT_NODE) return null
  const before = c.childNodes[range.startOffset - 1]
  const after = c.childNodes[range.startOffset]
  if (before instanceof Element && before.tagName !== 'BR') {
    const r = before.getBoundingClientRect()
    return { x: r.right, top: r.top, height: r.height }
  }
  const at = after instanceof Element ? after : (c as Element)
  const r = at.getBoundingClientRect()
  const rtl = at.matches(':dir(rtl)')
  return { x: rtl ? r.right : r.left, top: r.top, height: r.height }
}

/** ↑ (`up`) or ↓ would leave the prompt: the caret is on its first or last line (or there's none). */
function atEdge(editor: LexicalEditor, up: boolean): boolean {
  const root = editor.getRootElement()
  const sel = window.getSelection()
  if (!root || (sel && !sel.isCollapsed && root.contains(sel.anchorNode))) return false
  const caret = caretRect(editor)
  if (!caret) return true
  const s = getComputedStyle(root)
  const line = parseFloat(s.lineHeight) || parseFloat(s.fontSize) * 1.2
  const r = root.getBoundingClientRect()
  const first = r.top + parseFloat(s.paddingTop) - root.scrollTop
  const last = first + root.scrollHeight - parseFloat(s.paddingTop) - parseFloat(s.paddingBottom)
  const middle = caret.top + caret.height / 2
  return up ? middle - first < line : last - middle < line
}

/** The 2-point caret, where the selection is, while the prompt has the keyboard. */
function EditorCaret(props: { box: RefObject<HTMLDivElement | null> }) {
  const [editor] = useLexicalComposerContext()
  const [caret, setCaret] = useState<At | null>(null)
  // The way the language is written decides where an empty line starts.
  const direction = useDirection()
  useEffect(() => {
    const place = () => {
      const root = editor.getRootElement()
      const box = props.box.current
      const at = root && box && document.hasFocus() && document.activeElement === root ? caretRect(editor) : null
      if (!at || !root || !box) {
        setCaret(null)
        return
      }
      const b = box.getBoundingClientRect()
      const s = getComputedStyle(root)
      const height = Math.round(parseFloat(s.fontSize) * 1.2)
      setCaret((c) => ({
        x: at.x - b.left,
        y: at.top + (at.height - height) / 2 - b.top,
        height,
        moved: (c?.moved ?? 0) + 1,
      }))
    }
    const observer = new ResizeObserver(place)
    place()
    document.addEventListener('selectionchange', place)
    window.addEventListener('focus', place)
    window.addEventListener('blur', place)
    const offRoot = editor.registerRootListener((root, was) => {
      for (const [el, f] of [
        [was, 'removeEventListener'],
        [root, 'addEventListener'],
      ] as const) {
        if (!el) continue
        el[f]('focus', place)
        el[f]('blur', place)
        el[f]('scroll', place)
      }
      observer.disconnect()
      if (root) observer.observe(root)
    })
    const offUpdate = editor.registerUpdateListener(() => requestAnimationFrame(place))
    return () => {
      offRoot()
      offUpdate()
      observer.disconnect()
      document.removeEventListener('selectionchange', place)
      window.removeEventListener('focus', place)
      window.removeEventListener('blur', place)
      const root = editor.getRootElement()
      root?.removeEventListener('focus', place)
      root?.removeEventListener('blur', place)
      root?.removeEventListener('scroll', place)
    }
  }, [editor, props.box, direction])
  return caret && <Caret key={caret.moved} at={caret} />
}
