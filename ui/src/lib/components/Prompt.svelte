<script lang="ts">
  import { ArrowUp, CircleAlert, CornerDownRight, File as FileIcon, Folder, FolderGit2, Paperclip, User, X } from '@lucide/svelte'
  import type { Suggestion } from '../api/types/Suggestion'
  import type { WorkRef } from '../api/types/WorkRef'
  import {
    type Word,
    chipNode,
    fill,
    insert,
    nodes,
    pieces,
    placeAtEnd,
    replaceWord,
    serialize,
    textCaret,
    wordAtCaret,
  } from '../composer'
  import { MOD } from '../format'
  import { mention } from '../mentions'
  import { type Item, type Monism, size } from '../monism.svelte'
  import { MENTION_ICONS } from './Mention.svelte'

  // The prompt: what you tell monism. Links to work you paste show short, people and files are
  // suggested as you type (Tab takes one), and files come along by pasting, dropping, or the clip.
  let { monism, input = $bindable() }: { monism: Monism; input?: HTMLElement } = $props()

  const title = (item: Item) => (item.kind === 'note' ? item.note.title : item.decision.question)
  const placeholder = $derived(
    monism.replyTarget ? 'Ask about it, or say what to do instead…' : 'Tell monism what to do…',
  )
  const tip = $derived(
    monism.currentItem
      ? `Return sends to monism · ${MOD}Return replies to the open card`
      : 'Return sends · ↓ opens the cards · Tab takes a suggestion',
  )

  let editor: HTMLDivElement | undefined = $state()
  let picker: HTMLInputElement | undefined = $state()
  let dragging = $state(false)
  /** What the prompt said last time it and the draft agreed. */
  let last = ''
  /** The mouse is down in the prompt: the caret goes where you click, not to the end. */
  let pointing = false

  $effect(() => {
    input = editor
  })

  // The draft changed from elsewhere (sent, cleared, given back to retry): show it.
  $effect(() => {
    const draft = monism.draft
    if (!editor || draft === last) return
    last = draft
    fill(editor, draft)
    offers = []
    if (document.activeElement === editor) placeAtEnd(editor)
  })

  function sync() {
    if (!editor) return
    last = serialize(editor)
    monism.draft = last
  }

  function focusOnMount(node: HTMLElement) {
    node.focus()
  }

  function onfocus() {
    if (!editor || pointing) return
    const sel = document.getSelection()
    if (!sel || sel.rangeCount === 0 || !editor.contains(sel.anchorNode)) placeAtEnd(editor)
  }

  function oninput() {
    sync()
    // A link typed (not pasted) shows short once you type the space after it.
    linkBefore()
    lookup()
  }

  /** The word before the space just typed, if it's a link to work: as a chip. */
  function linkBefore() {
    if (!editor) return
    const caret = textCaret(editor)
    if (!caret) return
    const { node, offset: at } = caret
    if (!/\s/.test((node.textContent ?? '').charAt(at - 1))) return
    const before = (node.textContent ?? '').slice(0, at - 1)
    const m = /(\S+)$/.exec(before)
    if (!m) return
    const parts = pieces(m[1]!)
    const [only] = parts
    if (parts.length !== 1 || !only || !('chip' in only)) return
    const range = document.createRange()
    range.setStart(node, at - 1 - m[1]!.length)
    range.setEnd(node, at)
    insert(editor, nodes(parts), range)
    sync()
  }

  function onpaste(e: ClipboardEvent) {
    const data = e.clipboardData
    if (!data || !editor) return
    // Never the copied page's formatting: files are attached, text goes in as text.
    e.preventDefault()
    const files = [...data.files]
    if (files.length > 0) {
      monism.attach(files, 'paste')
      return
    }
    // Files copied in Finder may come only as their addresses: they're on this Mac, so their
    // paths are enough.
    const local = data
      .getData('text/uri-list')
      .split(/\r?\n/)
      .filter((u) => u.startsWith('file://'))
      .map((u) => decodeURIComponent(new URL(u).pathname))
    if (local.length > 0) {
      insert(
        editor,
        local.flatMap((path) => [
          chipNode({ kind: 'path', path, name: path.replace(/\/$/, '').split('/').pop() ?? path }),
          document.createTextNode(' '),
        ]),
      )
      sync()
      return
    }
    const text = data.getData('text/plain')
    if (!text) return
    insert(editor, nodes(pieces(text)))
    sync()
    if (pieces(text).some((p) => 'chip' in p)) monism.track('pasted_link', { chips: pieces(text).filter((p) => 'chip' in p).length })
  }

  // Files dropped anywhere on the panel come along with the next message.
  function hasFiles(e: DragEvent) {
    return [...(e.dataTransfer?.types ?? [])].includes('Files')
  }
  function ondragover(e: DragEvent) {
    if (!hasFiles(e)) return
    e.preventDefault()
    if (e.dataTransfer) e.dataTransfer.dropEffect = 'copy'
    dragging = true
  }
  function ondragleave(e: DragEvent) {
    // Out of the window altogether.
    if (e.relatedTarget === null) dragging = false
  }
  function ondrop(e: DragEvent) {
    dragging = false
    const files = [...(e.dataTransfer?.files ?? [])]
    if (files.length === 0) return
    e.preventDefault()
    monism.attach(files, 'drop')
    editor?.focus()
  }

  function picked() {
    if (!picker?.files) return
    monism.attach([...picker.files], 'mouse')
    picker.value = ''
    editor?.focus()
  }

  // Suggestions: what the word you're typing could be. Tab takes the highlighted one.
  type Offer = {
    kind: Suggestion['kind'] | 'ref'
    label: string
    detail: string | null
    value: string
    avatar: string | null
  }
  let offers = $state<Offer[]>([])
  let active = $state(0)
  let word: Word | null = null
  /** The word you closed suggestions on (Escape): none again until it changes. */
  let closedOn: string | null = null
  let timer: ReturnType<typeof setTimeout> | undefined
  let asking: AbortController | null = null

  /** Whether a word is worth suggesting for: `@` a name, `#` a PR or issue, a path, or a word
   * of three letters or more (a name or a project). */
  function worth(w: string): boolean {
    if (w.startsWith('@') || w.startsWith('#')) return w.length >= 2
    if (w.includes('/') || w.startsWith('~')) return true
    return w.length >= 3 && /^[\p{L}][\p{L}\p{N}._-]*$/u.test(w)
  }

  /** PRs and issues on the cards whose number starts with `w` (`#219`). */
  function refOffers(w: string): Offer[] {
    if (!w.startsWith('#')) return []
    const seen = new Set<string>()
    const out: Offer[] = []
    const add = (r: WorkRef, about: string) => {
      if (!r.url || seen.has(r.url) || !r.id.toLowerCase().startsWith(w.toLowerCase())) return
      seen.add(r.url)
      out.push({ kind: 'ref', label: r.id, detail: [r.repo, about].filter(Boolean).join(' · '), value: r.url, avatar: null })
    }
    for (const c of monism.brief.needs_you) for (const r of c.refs) add(r, c.question)
    for (const c of monism.brief.cards) for (const r of c.refs ?? []) add(r, c.title)
    return out.slice(0, 6)
  }

  function lookup() {
    clearTimeout(timer)
    asking?.abort()
    word = editor ? wordAtCaret(editor) : null
    const w = word?.text ?? null
    if (w === null || w === closedOn || !worth(w)) {
      offers = []
      return
    }
    closedOn = null
    const local = refOffers(w)
    offers = local
    active = 0
    if (w.startsWith('#')) return
    timer = setTimeout(async () => {
      const ask = new AbortController()
      asking = ask
      let found: Suggestion[] = []
      try {
        found = await monism.api.suggest(w, ask.signal)
      } catch {
        return
      }
      // Only if you're still on that word.
      if (ask.signal.aborted || !editor || wordAtCaret(editor)?.text !== w) return
      offers = [...local, ...found.map((s) => ({ ...s }))].slice(0, 8)
      active = 0
    }, 80)
  }

  function take(o: Offer) {
    if (!editor || !word) return
    const space = () => document.createTextNode(' ')
    if (o.kind === 'person') {
      replaceWord(editor, word, [chipNode({ kind: 'person', name: o.label, handle: o.value, avatar: o.avatar }), space()])
    } else if (o.kind === 'path' && o.value.endsWith('/')) {
      // A folder: keep going into it.
      const typed = word.text.slice(0, word.text.lastIndexOf('/') + 1)
      replaceWord(editor, word, [document.createTextNode(typed + o.label)])
    } else if (o.kind === 'path') {
      replaceWord(editor, word, [chipNode({ kind: 'path', path: o.value, name: o.label }), space()])
    } else if (o.kind === 'ref') {
      const m = mention(o.value)
      replaceWord(editor, word, m ? [chipNode({ kind: 'link', url: o.value, m }), space()] : [document.createTextNode(`${o.label} `)])
    } else {
      replaceWord(editor, word, [document.createTextNode(`${o.value} `)])
    }
    monism.track('suggestion_taken', { kind: o.kind })
    offers = []
    sync()
    if (o.kind === 'path' && o.value.endsWith('/')) lookup()
  }

  /** Keys while suggestions show: Tab takes one, ↑↓ choose, Escape closes them. */
  function onkeydown(e: KeyboardEvent) {
    if (offers.length === 0 || e.isComposing) return
    const handled = () => {
      e.preventDefault()
      e.stopPropagation()
    }
    if (e.key === 'Tab' && !e.shiftKey && !e.metaKey && !e.ctrlKey && !e.altKey) {
      handled()
      take(offers[active] ?? offers[0]!)
    } else if (e.key === 'ArrowDown' || e.key === 'ArrowUp') {
      handled()
      active = (active + (e.key === 'ArrowDown' ? 1 : -1) + offers.length) % offers.length
    } else if (e.key === 'Escape') {
      handled()
      closedOn = word?.text ?? null
      offers = []
    }
  }

  const icons = { person: User, path: FileIcon, project: FolderGit2 }
</script>

<svelte:window {ondragover} {ondragleave} {ondrop} onmouseup={() => (pointing = false)} />

<!-- Clicking into the prompt closes the open card: typing here is a new request (unless replying). -->
<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="prompt" onmousedown={() => monism.deselect()}>
  <div class="line">
    <svg class="ring" viewBox="0 0 16 16" width="15" height="15" aria-hidden="true"><circle cx="8" cy="8" r="5.6" /></svg>
    {#if monism.replyTarget}
      <span class="replying" data-testid="replying">
        <CornerDownRight size={12} />
        <span class="to">{title(monism.replyTarget)}</span>
        <button
          type="button"
          aria-label="Stop replying"
          onclick={(e) => {
            e.preventDefault()
            monism.replyTarget = null
            editor?.focus()
          }}><X size={12} /></button
        >
      </span>
    {/if}
    <div class="field">
      {#if monism.draft === ''}<span class="placeholder" aria-hidden="true">{placeholder}</span>{/if}
      <div
        class="editor"
        role="textbox"
        tabindex="0"
        aria-label="Message to monism"
        aria-multiline="true"
        aria-autocomplete="list"
        contenteditable="true"
        spellcheck="false"
        autocapitalize="off"
        title={tip}
        bind:this={editor}
        use:focusOnMount
        {oninput}
        {onpaste}
        {onkeydown}
        {onfocus}
        onmousedown={() => (pointing = true)}
        onmouseup={() => {
          pointing = false
          lookup()
        }}
        onkeyup={(e) => {
          if (e.key === 'ArrowLeft' || e.key === 'ArrowRight') lookup()
        }}
        onblur={() => (offers = [])}
      ></div>
    </div>
    <button type="button" class="clip" aria-label="Attach files" title="Attach files (or paste, or drop them here)" onclick={() => picker?.click()}
      ><Paperclip size={14} /></button
    >
    <input bind:this={picker} type="file" multiple hidden onchange={picked} />
    <!-- What Return does, for when you'd rather click. -->
    <button
      type="button"
      class="send"
      aria-label={monism.replyTarget ? 'Send reply' : 'Send'}
      title={monism.replyTarget ? 'Send to the card (Return)' : 'Send (Return)'}
      disabled={!monism.draft.trim() && monism.attachments.length === 0}
      onclick={() => {
        if (monism.replyTarget) void monism.reply(monism.replyTarget)
        else void monism.say()
        editor?.focus()
      }}><ArrowUp size={14} /></button
    >
  </div>

  {#if monism.attachments.length > 0}
    <div class="files" role="list" aria-label="Attached files">
      {#each monism.attachments as a (a.key)}
        <span class="file {a.state}" role="listitem" title={a.error ? `${a.name}: ${a.error}` : `${a.name}, ${size(a.size)}`}>
          {#if a.preview}<img src={a.preview} alt="" />{:else}<span class="kind"><FileIcon size={13} /></span>{/if}
          <span class="name">{a.name}</span>
          {#if a.state === 'uploading'}<span class="busy" role="status" aria-label="uploading"></span>{/if}
          {#if a.state === 'failed'}<span class="bad"><CircleAlert size={12} /></span>{/if}
          <button type="button" aria-label="Remove {a.name}" onclick={() => monism.unattach(a.key)}><X size={11} /></button>
        </span>
      {/each}
    </div>
  {/if}

  {#if offers.length > 0}
    <ul class="offers" role="listbox" aria-label="Suggestions">
      {#each offers as o, i (`${o.kind}:${o.value}`)}
        {@const Icon = o.kind === 'ref' ? null : o.kind === 'path' && o.value.endsWith('/') ? Folder : icons[o.kind]}
        <!-- svelte-ignore a11y_click_events_have_key_events -->
        <li
          role="option"
          aria-selected={i === active}
          class:active={i === active}
          onmousedown={(e) => {
            e.preventDefault()
            take(o)
          }}
          onmouseenter={() => (active = i)}
        >
          {#if o.avatar}
            <img class="avatar" src={o.avatar} alt="" />
          {:else if o.kind === 'ref'}
            {@const m = mention(o.value)}
            {@const RefIcon = m ? MENTION_ICONS[m.kind] : FileIcon}
            <span class="icon {m?.kind}"><RefIcon size={13} /></span>
          {:else if Icon}
            <span class="icon"><Icon size={13} /></span>
          {/if}
          <span class="label">{o.label}</span>
          {#if o.detail}<span class="detail">{o.detail}</span>{/if}
        </li>
      {/each}
    </ul>
  {/if}

  {#if dragging}
    <div class="drop" aria-hidden="true"><Paperclip size={16} /> Drop to attach</div>
  {/if}
</div>

<style>
  .prompt {
    position: relative;
    padding: 12px 16px;
    border-bottom: 1px solid var(--border);
    background: var(--bg);
    cursor: text;
  }
  .line {
    display: flex;
    align-items: flex-start;
    gap: 10px;
  }
  /* monism's mark: a bold ring. */
  .ring {
    flex: none;
    margin-top: 3px;
    fill: none;
    stroke: var(--accent);
    stroke-width: 2.6;
  }
  .replying {
    flex: none;
    display: inline-flex;
    align-items: center;
    gap: 5px;
    max-width: 40%;
    margin-top: 1px;
    padding: 2px 4px 2px 8px;
    border-radius: 999px;
    border: 1px solid var(--border-strong);
    background: var(--raised);
    color: var(--muted);
    font: 12px var(--sans);
  }
  .to {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .replying button,
  .file button {
    display: inline-flex;
    padding: 2px;
    border: 0;
    border-radius: 999px;
    background: none;
    color: inherit;
  }
  .replying button:hover,
  .file button:hover {
    background: var(--hover);
  }
  .field {
    position: relative;
    flex: 1;
    min-width: 0;
  }
  .placeholder {
    position: absolute;
    inset: 0 auto auto 0;
    color: var(--dim);
    font: 15px/1.4 var(--sans);
    pointer-events: none;
    white-space: nowrap;
  }
  .editor {
    min-height: 21px;
    max-height: 132px;
    overflow-y: auto;
    outline: none;
    color: var(--text);
    font: 15px/1.4 var(--sans);
    caret-color: var(--cursor);
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }
  /* A chip: a link to work, a person, a file. One unit; Backspace takes it whole. */
  .editor :global(.chip) {
    display: inline-flex;
    align-items: center;
    gap: 3px;
    margin: 0 1px;
    padding: 0 7px 0 5px;
    border-radius: 999px;
    background: var(--hover);
    font-size: 13.5px;
    font-weight: 500;
    line-height: 1.45;
    white-space: nowrap;
    vertical-align: 1px;
    user-select: all;
    cursor: default;
  }
  .clip {
    flex: none;
    display: inline-flex;
    margin-top: 1px;
    padding: 3px;
    border: 0;
    border-radius: 6px;
    background: none;
    color: var(--dim);
  }
  .clip:hover {
    color: var(--text);
    background: var(--hover);
  }
  .send {
    flex: none;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 24px;
    height: 24px;
    margin-top: -1px;
    padding: 0;
    border: 0;
    border-radius: 999px;
    background: var(--text);
    color: var(--panel);
  }
  .send:hover:not(:disabled) {
    background: color-mix(in srgb, var(--text) 82%, var(--panel));
  }
  .send:disabled {
    background: var(--hover);
    color: var(--dim);
  }
  .files {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    margin: 9px 0 0 25px;
  }
  .file {
    box-sizing: border-box;
    display: inline-flex;
    align-items: center;
    gap: 6px;
    max-width: 240px;
    height: var(--pill-h);
    padding: 0 3px 0 3px;
    border: 1px solid var(--border-strong);
    border-radius: 999px;
    background: var(--raised);
    color: var(--muted);
    font: 12px var(--sans);
    cursor: default;
  }
  .file img {
    width: 18px;
    height: 18px;
    border-radius: 999px;
    object-fit: cover;
  }
  .file .kind {
    display: inline-flex;
    padding: 0 0 0 4px;
    color: var(--dim);
  }
  .file .name {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .file.uploading {
    opacity: 0.65;
  }
  .file.failed {
    border-color: color-mix(in srgb, var(--red) 50%, transparent);
    color: var(--red);
  }
  .bad {
    display: inline-flex;
  }
  .busy {
    width: 9px;
    height: 9px;
    border: 1.5px solid var(--dim);
    border-top-color: transparent;
    border-radius: 50%;
    animation: turn 0.8s linear infinite;
  }
  @keyframes turn {
    to {
      transform: rotate(360deg);
    }
  }
  .offers {
    position: absolute;
    z-index: 5;
    top: calc(100% - 4px);
    left: 38px;
    right: 16px;
    max-width: 460px;
    margin: 0;
    padding: 4px;
    list-style: none;
    border: 1px solid var(--border-strong);
    border-radius: 10px;
    background: var(--panel);
    box-shadow: 0 8px 24px rgb(0 0 0 / 0.18);
    cursor: default;
  }
  .offers li {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 5px 8px;
    border-radius: 6px;
    font: 13px var(--sans);
  }
  .offers li.active {
    background: var(--hover);
  }
  .offers .icon {
    display: inline-flex;
    color: var(--dim);
  }
  .offers .icon.pr {
    color: var(--green);
  }
  .offers .avatar {
    width: 18px;
    height: 18px;
    border-radius: 50%;
    object-fit: cover;
  }
  .offers .label {
    flex: none;
    color: var(--text);
  }
  .offers .detail {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    color: var(--dim);
  }
  .drop {
    position: fixed;
    inset: 6px;
    z-index: 20;
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 8px;
    border: 1.5px dashed var(--dim);
    border-radius: var(--radius);
    background: color-mix(in srgb, var(--panel) 88%, transparent);
    color: var(--text);
    font: 500 14px var(--sans);
    pointer-events: none;
  }
</style>
