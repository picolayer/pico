// What sits in the prompt's text besides letters, each a chip: someone you @-mentioned (their name,
// and their card under the pointer), a file attached (its picture or kind and name; what it is under
// the pointer), and a link (its page's icon and title, or the PR or issue Pico knows it as). A chip
// goes as one with Backspace. Each says what it adds to what's sent (draft.ts): a mention its
// name, a link its address, a file nothing (it goes along beside the text).

import {
  $applyNodeReplacement,
  DecoratorNode,
  type LexicalNode,
  type NodeKey,
  type SerializedLexicalNode,
  type Spread,
} from 'lexical'
import { type JSX, createContext, useContext, useEffect, useState } from 'react'
import { File, FileText, Film, Image, Link2, LoaderCircle, TriangleAlert } from 'lucide-react'
import type { Entity } from '../../../shared/protocol'
import { useApi } from '../../api'
import { useT } from '../../i18n'
import { Initials, PersonTrigger } from '../People'
import { PreviewTrigger } from '../Preview'
import { useAttaching } from './uploads'
import { useLinkPreview } from './links'

/** What chips look things up in: the hub's entities, by key. */
export const ChipWorld = createContext<Map<string, Entity>>(new Map())

// ── Someone mentioned ─────────────────────────────────────────────────────────────────────

type SerializedMention = Spread<{ entity: string; name: string }, SerializedLexicalNode>

export class MentionNode extends DecoratorNode<JSX.Element> {
  __entity: string
  __name: string

  static override getType(): string {
    return 'pico-mention'
  }

  static override clone(node: MentionNode): MentionNode {
    return new MentionNode(node.__entity, node.__name, node.__key)
  }

  static override importJSON(json: SerializedMention): MentionNode {
    return $createMentionNode(json.entity, json.name)
  }

  constructor(entity: string, name: string, key?: NodeKey) {
    super(key)
    this.__entity = entity
    this.__name = name
  }

  override exportJSON(): SerializedMention {
    return { ...super.exportJSON(), entity: this.__entity, name: this.__name }
  }

  override createDOM(): HTMLElement {
    const span = document.createElement('span')
    span.className = 'chip-host'
    return span
  }

  override updateDOM(): false {
    return false
  }

  override isInline(): true {
    return true
  }

  override getTextContent(): string {
    return `@${this.__name}`
  }

  getEntity(): string {
    return this.getLatest().__entity
  }

  override decorate(): JSX.Element {
    return <MentionChip entity={this.__entity} name={this.__name} />
  }
}

export function $createMentionNode(entity: string, name: string): MentionNode {
  return $applyNodeReplacement(new MentionNode(entity, name))
}

export const $isMentionNode = (node: LexicalNode | null | undefined): node is MentionNode => node instanceof MentionNode

function MentionChip(props: { entity: string; name: string }) {
  const e = useContext(ChipWorld).get(props.entity)
  const chip = (
    <span className="token mention" data-testid="mention" data-entity={props.entity}>
      {e?.type === 'person' && <Initials person={e} />}
      <span className="chip-name">{props.name}</span>
    </span>
  )
  // A person's card under the pointer, and theirs in full when clicked.
  return e?.type === 'person' ? (
    <PersonTrigger person={e}>{chip}</PersonTrigger>
  ) : (
    <PreviewTrigger target={props.entity}>{chip}</PreviewTrigger>
  )
}

// ── A file attached ───────────────────────────────────────────────────────────────────────

type SerializedUpload = Spread<{ upload: string }, SerializedLexicalNode>

export class UploadNode extends DecoratorNode<JSX.Element> {
  __upload: string

  static override getType(): string {
    return 'pico-upload'
  }

  static override clone(node: UploadNode): UploadNode {
    return new UploadNode(node.__upload, node.__key)
  }

  static override importJSON(json: SerializedUpload): UploadNode {
    return $createUploadNode(json.upload)
  }

  constructor(upload: string, key?: NodeKey) {
    super(key)
    this.__upload = upload
  }

  override exportJSON(): SerializedUpload {
    return { ...super.exportJSON(), upload: this.__upload }
  }

  override createDOM(): HTMLElement {
    const span = document.createElement('span')
    span.className = 'chip-host'
    return span
  }

  override updateDOM(): false {
    return false
  }

  override isInline(): true {
    return true
  }

  override getTextContent(): string {
    return ''
  }

  getUpload(): string {
    return this.getLatest().__upload
  }

  override decorate(): JSX.Element {
    return <UploadChip id={this.__upload} />
  }
}

export function $createUploadNode(upload: string): UploadNode {
  return $applyNodeReplacement(new UploadNode(upload))
}

export const $isUploadNode = (node: LexicalNode | null | undefined): node is UploadNode => node instanceof UploadNode

/** An icon for a file of media type `type` (or, not yet known, named `name`). */
export function KindIcon(props: { type: string; name: string; size?: number }) {
  const size = props.size ?? 14
  const ext = props.name.split('.').pop()?.toLowerCase() ?? ''
  if (props.type.startsWith('image/') || /^(png|jpe?g|gif|webp|heic|tiff?)$/.test(ext)) return <Image size={size} />
  if (props.type.startsWith('video/') || /^(mov|mp4|m4v|webm)$/.test(ext)) return <Film size={size} />
  if (props.type.startsWith('text/') || /^(txt|md|csv|json|log)$/.test(ext)) return <FileText size={size} />
  return <File size={size} />
}

function UploadChip(props: { id: string }) {
  const t = useT()
  const a = useAttaching(props.id)
  if (!a) return null
  return (
    <PreviewTrigger target={`upload:${a.id}`}>
      <span
        className="token upload"
        data-testid="attachment"
        data-state={a.state}
        title={a.state === 'failed' ? t.prompt.couldntAttach(a.name) : undefined}
      >
        {a.state === 'sending' ? (
          <LoaderCircle size={14} className="spin" aria-label={t.prompt.attaching} />
        ) : a.state === 'failed' ? (
          <TriangleAlert size={14} className="bad" aria-label={t.prompt.couldntAttach(a.name)} />
        ) : a.picture && a.type.startsWith('image/') ? (
          <img className="chip-picture" src={a.picture} alt="" />
        ) : (
          <KindIcon type={a.type} name={a.name} />
        )}
        <span className="chip-name">{a.name}</span>
      </span>
    </PreviewTrigger>
  )
}

// ── A link ────────────────────────────────────────────────────────────────────────────────

type SerializedLink = Spread<{ url: string }, SerializedLexicalNode>

export class LinkNode extends DecoratorNode<JSX.Element> {
  __url: string

  static override getType(): string {
    return 'pico-link'
  }

  static override clone(node: LinkNode): LinkNode {
    return new LinkNode(node.__url, node.__key)
  }

  static override importJSON(json: SerializedLink): LinkNode {
    return $createLinkNode(json.url)
  }

  constructor(url: string, key?: NodeKey) {
    super(key)
    this.__url = url
  }

  override exportJSON(): SerializedLink {
    return { ...super.exportJSON(), url: this.__url }
  }

  override createDOM(): HTMLElement {
    const span = document.createElement('span')
    span.className = 'chip-host'
    return span
  }

  override updateDOM(): false {
    return false
  }

  override isInline(): true {
    return true
  }

  override getTextContent(): string {
    return this.__url
  }

  override decorate(): JSX.Element {
    return <LinkChip url={this.__url} />
  }
}

export function $createLinkNode(url: string): LinkNode {
  return $applyNodeReplacement(new LinkNode(url))
}

export const $isLinkNode = (node: LexicalNode | null | undefined): node is LinkNode => node instanceof LinkNode

/** The PR or issue Pico knows at `url`, if any. */
function useRefAt(url: string) {
  const world = useContext(ChipWorld)
  for (const e of world.values()) if (e.type === 'ref' && e.url === url) return e
  return undefined
}

function LinkChip(props: { url: string }) {
  const known = useRefAt(props.url)
  const page = useLinkPreview(known ? null : props.url)
  const host = hostOf(props.url)
  return (
    <PreviewTrigger target={known ? known.key : `link:${props.url}`}>
      <span className="token link-chip" data-testid="link-chip" data-url={props.url}>
        {page?.icon ? <img className="chip-icon" src={page.icon} alt="" /> : <Link2 size={14} />}
        <span className="chip-name">
          {known
            ? `${known.repo ? `${known.repo}#${known.number ?? ''}` : ''} ${known.title}`.trim()
            : (page?.title ?? host)}
        </span>
      </span>
    </PreviewTrigger>
  )
}

/** `url`'s host, without `www.`. */
export function hostOf(url: string): string {
  try {
    return new URL(url).hostname.replace(/^www\./, '')
  } catch {
    return url
  }
}

/** A picture of the file at `path` as the Finder shows it, once made. */
export function useThumbnail(path: string | null, size: number): string | null {
  const api = useApi()
  const [picture, setPicture] = useState<{ path: string; url: string | null } | null>(null)
  useEffect(() => {
    if (!path) return
    let current = true
    void api.thumbnail(path, size).then((url) => current && setPicture({ path, url }))
    return () => {
      current = false
    }
  }, [api, path, size])
  return picture && picture.path === path ? picture.url : null
}
