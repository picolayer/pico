<script lang="ts">
  import {
    ArrowUp,
    Camera,
    CircleAlert,
    CornerDownRight,
    Eye,
    File as FileIcon,
    FilePen,
    Folder,
    FolderGit2,
    Hand,
    Hash,
    Mic,
    Paperclip,
    Plus,
    ShieldAlert,
    ShieldCheck,
    User,
    Video,
    X,
  } from '@lucide/svelte'
  import { ContextMenu, DropdownMenu } from 'bits-ui'
  import { tick } from 'svelte'
  import { onCloseMenus } from '../menus'
  import type { Access } from '../api/types/Access'
  import type { Suggestion } from '../api/types/Suggestion'
  import type { WorkRef } from '../api/types/WorkRef'
  import {
    chipNode,
    backspaceGuard,
    fill,
    setChipPreviews,
    guardChips,
    insert,
    nodes,
    pieces,
    placeAtEnd,
    replaceWord,
    serialize,
    textCaret,
    type Word,
    wordAtCaret,
  } from '../composer'
  import { MOD } from '../format'
  import { mention } from '../mentions'
  import { type Item, type Pico, longPaste, size } from '../pico.svelte'
  import { MENTION_ICONS } from './Mention.svelte'
  import Saying from './Saying.svelte'
  import { placeholder as friendly } from '../placeholder'

  // The prompt: what you tell Pico. Links to work you paste show short, people and files are
  // suggested as you type (Tab takes one), and files come along by pasting, dropping, or the clip.
  let { pico, input = $bindable() }: { pico: Pico; input?: HTMLElement } = $props()

  const title = (item: Item) => (item.kind === 'note' ? item.note.title : item.decision.question)
  const placeholder = $derived(
    pico.replyTarget ? 'Ask about it, or say what to do instead…' : friendly(new Date(), pico.turn),
  )
  const tip = $derived(
    pico.currentItem
      ? `Return sends to Pico · ${MOD}Return replies to the open card`
      : 'Return sends · ↓ opens the cards · Tab takes a suggestion',
  )

  let editor: HTMLDivElement | undefined = $state()

  // Page chips say what their page is, asking Pico (which keeps what it's told).
  setChipPreviews((url) => pico.preview(url))

  let picker: HTMLInputElement | undefined = $state()

  /** What work may do without asking you, each with what it means. */
  const ACCESS = [
    { value: 'ask', label: 'Ask for approval', detail: 'Edits and commands ask you; reading never does', icon: Hand },
    { value: 'edits', label: 'Accept edits', detail: 'Changes to its own files go ahead; commands ask', icon: FilePen },
    { value: 'lead', label: 'Approve for me', detail: 'Pico allows what shows no sign of harm; the rest asks', icon: ShieldCheck },
    { value: 'full', label: 'Full access', detail: 'Everything goes ahead, without asking', icon: ShieldAlert },
  ] as const

  const accessShown = $derived(ACCESS.find((a) => a.value === pico.access) ?? ACCESS[0])

  /** A menu closed: typing goes back to the prompt (not to its button). */
  let adding = $state(false)
  let shielding = $state(false)
  /** The attachment whose right-click menu is open. */
  let chipMenu = $state<number | null>(null)
  // Gone with the island, or when Pico loses focus.
  $effect(() =>
    onCloseMenus(() => {
      adding = false
      shielding = false
      chipMenu = null
    }),
  )

  function backToPrompt(e: Event) {
    e.preventDefault()
    editor?.focus()
  }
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
    const draft = pico.draft
    if (!editor || draft === last) return
    last = draft
    fill(editor, draft)
    offers = []
    if (document.activeElement === editor) placeAtEnd(editor)
  })

  function sync() {
    if (!editor) return
    last = serialize(editor)
    pico.draft = last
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
    // A chip you've cleared the text before still has somewhere for the caret.
    if (editor) guardChips(editor)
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
      pico.attach(files, 'paste')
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
    // A long paste (a log, a document) goes along as a file the lead reads, not into the message.
    if (longPaste(text)) {
      pico.attachPasted(text)
      return
    }
    insert(editor, nodes(pieces(text)))
    sync()
    if (pieces(text).some((p) => 'chip' in p)) pico.track('pasted_link', { chips: pieces(text).filter((p) => 'chip' in p).length })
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
    pico.attach(files, 'drop')
    editor?.focus()
  }

  function picked() {
    if (!picker?.files) return
    pico.attach([...picker.files], 'mouse')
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
  /** Where the pointer last was over the suggestions. Pointing picks one only when it moves: the
   * list appearing under a pointer that's still isn't a choice (the first stays picked). */
  let pointer: { x: number; y: number } | null = null
  function pointed(e: MouseEvent, i: number) {
    const moved = pointer !== null && (pointer.x !== e.screenX || pointer.y !== e.screenY)
    pointer = { x: e.screenX, y: e.screenY }
    if (moved) active = i
  }
  let word: Word | null = null
  /** The word you closed suggestions on (Escape): none again until it changes. */
  let closedOn: string | null = null
  let timer: ReturnType<typeof setTimeout> | undefined
  let asking: AbortController | null = null

  /** Whether a word is worth suggesting for: `@` a name, `#` a PR or issue, a path, or a word
   * of three letters or more (a project). People only after `@`. */
  function worth(w: string): boolean {
    if (w.startsWith('@') || w.startsWith('#')) return w.length >= 2
    if (w.includes('/') || w.startsWith('~')) return true
    return w.length >= 3 && /^[\p{L}][\p{L}\p{N}._-]*$/u.test(w)
  }

  /** The word the suggestions shown are for. */
  let shown: string | null = null

  /** Of `list`, what still fits `w`: a path whose name starts with what's typed after its last
   * slash (or after `~`); a person or anything else whose name has what's typed. */
  function narrow(list: Offer[], w: string): Offer[] {
    const seg = (w.split('/').pop() ?? '').replace(/^~/, '').toLowerCase()
    const typed = w.replace(/^[@~]/, '').toLowerCase()
    return list.filter((o) =>
      o.kind === 'path' ? o.label.toLowerCase().startsWith(seg) : `${o.label} ${o.value}`.toLowerCase().includes(typed),
    )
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
    for (const c of pico.brief.needs_you) for (const r of c.refs) add(r, c.question)
    for (const c of pico.brief.cards) for (const r of c.refs ?? []) add(r, c.title)
    return out.slice(0, 6)
  }

  function lookup() {
    clearTimeout(timer)
    asking?.abort()
    word = editor ? wordAtCaret(editor) : null
    const w = word?.text ?? null
    if (w === null || w === closedOn || !worth(w)) {
      offers = []
      shown = null
      return
    }
    closedOn = null
    const local = refOffers(w)
    // Typing on in the same word narrows what's shown at once, while the rest is asked for (the
    // list emptied and came back, or closed, as you typed).
    const narrowed = shown !== null && w.startsWith(shown) ? narrow(offers, w) : []
    shown = w
    offers = local.length > 0 ? local : narrowed
    active = 0
    pointer = null
    // `#` and a number: a PR or issue on the cards (above). `#` and a name: a Slack channel.
    if (/^#\d/.test(w)) return
    timer = setTimeout(async () => {
      const ask = new AbortController()
      asking = ask
      let found: Suggestion[] = []
      try {
        found = await pico.api.suggest(w, ask.signal)
      } catch {
        return
      }
      // Only if you're still on that word.
      if (ask.signal.aborted || !editor || wordAtCaret(editor)?.text !== w) return
      // People only after `@`: a plain word is a word, not a name to look up.
      const fits = found.filter((s) => s.kind !== 'person' || w.startsWith('@'))
      offers = [...local, ...fits.map((s) => ({ ...s }))].slice(0, 8)
      active = 0
      pointer = null
    }, 80)
  }

  function take(o: Offer) {
    if (!editor || !word) return
    const space = () => document.createTextNode(' ')
    if (o.kind === 'person') {
      replaceWord(editor, word, [chipNode({ kind: 'person', name: o.label, handle: o.value, avatar: o.avatar }), space()])
    } else if (o.kind === 'path' && o.value.endsWith('/')) {
      // A folder: keep going into it. `~Ap` (no slash yet) is your home folder's: `~/Applications/`.
      const slash = word.text.lastIndexOf('/')
      const typed = slash >= 0 ? word.text.slice(0, slash + 1) : word.text.startsWith('~') ? '~/' : ''
      replaceWord(editor, word, [document.createTextNode(typed + o.label)])
    } else if (o.kind === 'path') {
      replaceWord(editor, word, [chipNode({ kind: 'path', path: o.value, name: o.label }), space()])
    } else if (o.kind === 'channel') {
      replaceWord(editor, word, [chipNode({ kind: 'channel', name: o.label, id: o.value, about: o.detail }), space()])
    } else if (o.kind === 'ref') {
      const m = mention(o.value)
      replaceWord(editor, word, m ? [chipNode({ kind: 'link', url: o.value, m }), space()] : [document.createTextNode(`${o.label} `)])
    } else {
      replaceWord(editor, word, [document.createTextNode(`${o.value} `)])
    }
    pico.track('suggestion_taken', { kind: o.kind })
    offers = []
    sync()
    if (o.kind === 'path' && o.value.endsWith('/')) lookup()
  }

  /** Keys while suggestions show: Tab takes one, ↑↓ choose, Escape closes them. */
  function onkeydown(e: KeyboardEvent) {
    // Backspace over the invisible character by a chip: past it (see `backspaceGuard`).
    if (e.key === 'Backspace' && !e.isComposing && editor && backspaceGuard(editor)) {
      e.preventDefault()
      return
    }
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

  const icons = { person: User, path: FileIcon, project: FolderGit2, channel: Hash }

  /** Look at an attached file before it goes. */
  function preview(a: { key: number; name: string; label?: string }) {
    pico.read({ kind: 'file', key: a.key, title: a.label ?? a.name }, 'mouse')
  }

  /** Take an attachment off; the one beside it is selected, or the prompt when none's left. */
  function remove(key: number, i: number) {
    pico.unattach(key)
    void tick().then(() => {
      const chips = [...document.querySelectorAll<HTMLElement>('.files .file')]
      ;(chips[Math.min(i, chips.length - 1)] ?? editor)?.focus()
    })
  }

  function fileKey(e: KeyboardEvent, a: { key: number; name: string; label?: string }, i: number) {
    const chips = [...document.querySelectorAll<HTMLElement>('.files .file')]
    if (e.key === ' ') {
      e.preventDefault()
      e.stopPropagation()
      pico.read({ kind: 'file', key: a.key, title: a.label ?? a.name }, 'key')
    } else if (e.key === 'Backspace' || e.key === 'Delete') {
      e.preventDefault()
      e.stopPropagation()
      remove(a.key, i)
    } else if (e.key === 'ArrowLeft' || e.key === 'ArrowRight') {
      e.preventDefault()
      e.stopPropagation()
      chips[i + (e.key === 'ArrowLeft' ? -1 : 1)]?.focus()
    } else if (e.key === 'Escape') {
      e.preventDefault()
      e.stopPropagation()
      editor?.focus()
    }
  }
</script>

<svelte:window {ondragover} {ondragleave} {ondrop} onmouseup={() => (pointing = false)} />

<!-- Clicking into the prompt closes the open card: typing here is a new request (unless replying). -->
<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="prompt" onmousedown={() => pico.deselect()}>
  <!-- What you're replying to, on a line of its own: what you type gets the whole width. -->
  {#if pico.replyTarget}
    <span class="replying" data-testid="replying">
      <CornerDownRight size={12} />
      <span class="to">{title(pico.replyTarget)}</span>
      <button
        type="button"
        aria-label="Stop replying"
        onclick={(e) => {
          e.preventDefault()
          pico.replyTarget = null
          editor?.focus()
        }}><X size={12} /></button
      >
    </span>
  {/if}
  <div class="line">
    {#if pico.saying}
      <Saying at={pico.saying.at} secs={pico.hold?.secs ?? 5} onundo={() => {
        pico.unsay('mouse')
        editor?.focus()
      }} />
    {/if}
    <div class="field">
      {#if pico.draft === ''}<span class="placeholder" aria-hidden="true">{placeholder}</span>{/if}
      <div
        class="editor"
        role="textbox"
        tabindex="0"
        aria-label="Message to Pico"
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
    <!-- What goes with the message (files, a screenshot, a recording, your voice), in a menu. -->
    <DropdownMenu.Root bind:open={adding}>
      <DropdownMenu.Trigger class="clip" aria-label="Add" title="Add files, a screenshot, a recording, or dictate"
        ><Plus size={15} /></DropdownMenu.Trigger
      >
      <DropdownMenu.Portal>
        <DropdownMenu.Content class="menu" side="top" align="end" sideOffset={8} onCloseAutoFocus={backToPrompt}>
          <DropdownMenu.Item class="menu-item" onSelect={() => picker?.click()}
            ><Paperclip size={14} /> Add files<span class="menu-hint">or paste, or drop</span></DropdownMenu.Item
          >
          {#if pico.host.capture}
            <!-- Part of the screen, straight onto the prompt: a screenshot, or a recording. -->
            <DropdownMenu.Item class="menu-item" onSelect={() => void pico.capture(false, 'mouse')}
              ><Camera size={14} /> Screenshot<span class="menu-hint">Space: a window</span></DropdownMenu.Item
            >
            <DropdownMenu.Item class="menu-item" onSelect={() => void pico.capture(true, 'mouse')}
              ><Video size={14} /> Record the screen</DropdownMenu.Item
            >
          {/if}
          {#if pico.host.dictate}
            <DropdownMenu.Separator class="menu-sep" />
            <DropdownMenu.Item
              class="menu-item"
              onSelect={() => {
                editor?.focus()
                pico.dictate('mouse')
              }}><Mic size={14} /> Dictate{#if pico.dictateOnHotkey}<span class="menu-hint">⌥Space</span>{/if}</DropdownMenu.Item
            >
          {/if}
        </DropdownMenu.Content>
      </DropdownMenu.Portal>
    </DropdownMenu.Root>
    <!-- How much work may do without asking you. -->
    <DropdownMenu.Root bind:open={shielding}>
      <DropdownMenu.Trigger class="clip access {pico.access}" aria-label="Access: {accessShown.label}" title="What work may do without asking: {accessShown.label}"
        ><accessShown.icon size={14} /></DropdownMenu.Trigger
      >
      <DropdownMenu.Portal>
        <DropdownMenu.Content class="menu wide" side="top" align="end" sideOffset={8} onCloseAutoFocus={backToPrompt}>
          <div class="menu-label">What work may do without asking</div>
          <DropdownMenu.RadioGroup value={pico.access} onValueChange={(v) => v && void pico.setAccess(v as Access, 'mouse')}>
            {#each ACCESS as a (a.value)}
              <DropdownMenu.RadioItem value={a.value} class="menu-item access-item {a.value}">
                {#snippet children({ checked })}
                  <span class="menu-check" aria-hidden="true">{checked ? '●' : ''}</span>
                  <a.icon size={14} />
                  <span class="menu-text"><span>{a.label}</span><span class="menu-detail">{a.detail}</span></span>
                {/snippet}
              </DropdownMenu.RadioItem>
            {/each}
          </DropdownMenu.RadioGroup>
        </DropdownMenu.Content>
      </DropdownMenu.Portal>
    </DropdownMenu.Root>
    <input bind:this={picker} type="file" multiple hidden aria-label="Files to attach" onchange={picked} />
    <!-- What Return does, for when you'd rather click. -->
    <button
      type="button"
      class="send"
      aria-label={pico.replyTarget ? 'Send reply' : 'Send'}
      title={pico.replyTarget ? 'Send to the card (Return)' : 'Send (Return)'}
      disabled={!pico.draft.trim() && pico.attachments.length === 0}
      onclick={() => {
        if (pico.replyTarget) void pico.reply(pico.replyTarget)
        else void pico.say()
        editor?.focus()
      }}><ArrowUp size={14} /></button
    >
  </div>

  {#if pico.attachments.length > 0}
    <div class="files" role="list" aria-label="Attached files">
      {#each pico.attachments as a, i (a.key)}
        <!-- Selected (a click), Space previews it, as in Finder; so does a double click, or Preview
             in its right-click menu. Delete removes it; ← → move along. -->
        <ContextMenu.Root open={chipMenu === a.key} onOpenChange={(o) => (chipMenu = o ? a.key : null)}>
          <ContextMenu.Trigger
            class="file {a.state}"
            role="listitem"
            tabindex={0}
            aria-label="{a.label ?? a.name}, {size(a.size)}"
            title={a.error ? `${a.name}: ${a.error}` : `${a.name}, ${size(a.size)} (Space to preview)`}
            ondblclick={() => preview(a)}
            onkeydown={(e: KeyboardEvent) => fileKey(e, a, i)}
          >
            {#if a.preview}<img src={a.preview} alt="" />{:else}<span class="kind"><FileIcon size={13} /></span>{/if}
            <span class="name">{a.label ?? a.name}</span>
            {#if a.state === 'uploading'}<span class="busy" role="status" aria-label="uploading"></span>{/if}
            {#if a.state === 'failed'}<span class="bad"><CircleAlert size={12} /></span>{/if}
            <button type="button" tabindex={-1} aria-label="Remove {a.label ?? a.name}" onclick={() => pico.unattach(a.key)}><X size={11} /></button>
          </ContextMenu.Trigger>
          <ContextMenu.Portal>
            <ContextMenu.Content class="menu">
              <ContextMenu.Item class="menu-item" onSelect={() => preview(a)}><Eye size={14} /> Preview<span class="menu-hint">Space</span></ContextMenu.Item>
              <ContextMenu.Item class="menu-item" onSelect={() => remove(a.key, i)}><X size={14} /> Remove<span class="menu-hint">⌫</span></ContextMenu.Item>
            </ContextMenu.Content>
          </ContextMenu.Portal>
        </ContextMenu.Root>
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
          onmousemove={(e) => pointed(e, i)}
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
  /* Framed, apart from what's around it: plainly where you type. Its edge doesn't change with
     focus: a click elsewhere hands focus back to it, and the edge blinked each time. */
  .prompt {
    position: relative;
    margin: 8px 12px 4px;
    padding: 12px 16px;
    border: 1px solid var(--border-strong);
    border-radius: 12px;
    background: var(--tint);
    cursor: default;
  }
  .line {
    display: flex;
    align-items: flex-start;
    gap: 10px;
  }
  /* pico's mark: a bold ring. */
  .replying {
    box-sizing: border-box;
    display: inline-flex;
    align-items: center;
    gap: 5px;
    max-width: 100%;
    margin: 0 0 8px;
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
  .files :global(.file button) {
    display: inline-flex;
    padding: 2px;
    border: 0;
    border-radius: 999px;
    background: none;
    color: inherit;
  }
  .replying button:hover,
  .files :global(.file button:hover) {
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
  /* Only where you type shows the text cursor: not the gaps between the icons. */
  .editor {
    cursor: text;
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
  /* A chip: a link to work, a person, a file. One unit; Backspace takes it whole. Inline, like
     text (not a box): beside a box, WebKit drew the caret at the box's height and against its
     edge, and End stopped at it. */
  .editor :global(.chip) {
    display: inline;
    margin: 0 1px;
    padding: 2px 7px 2px 5px;
    border-radius: 999px;
    background: var(--hover);
    font-size: 13.5px;
    font-weight: 500;
    white-space: nowrap;
    user-select: all;
    cursor: default;
  }
  .editor :global(.chip .icon),
  .editor :global(.chip .avatar) {
    margin-right: 3px;
    vertical-align: -2px;
  }
  /* Icon buttons: room around the icon, so its hover background isn't tight on it. The line
     keeps its height. */
  /* Global: the menus' buttons are bits-ui's, which scoped styles don't reach. */
  .prompt :global(.clip) {
    flex: none;
    display: inline-flex;
    margin: -4px -1px -2px;
    padding: 7px;
    border: 0;
    border-radius: 8px;
    background: none;
    color: var(--dim);
    outline: none;
  }
  .prompt :global(.clip:hover),
  .prompt :global(.clip[data-state='open']),
  .prompt :global(.clip:focus-visible) {
    color: var(--text);
    background: var(--hover);
  }
  /* Full access stands out: the one choice that never asks. */
  .prompt :global(.clip.access.full) {
    color: var(--yellow);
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
  .files :global(.file) {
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
  .files :global(.file:focus-visible),
  .files :global(.file:focus) {
    outline: none;
    border-color: var(--accent);
    color: var(--text);
  }
  .files :global(.file img) {
    width: 18px;
    height: 18px;
    border-radius: 999px;
    object-fit: cover;
  }
  .files :global(.file .kind) {
    display: inline-flex;
    padding: 0 0 0 4px;
    color: var(--dim);
  }
  .files :global(.file .name) {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .files :global(.file.uploading) {
    opacity: 0.65;
  }
  .files :global(.file.failed) {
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
