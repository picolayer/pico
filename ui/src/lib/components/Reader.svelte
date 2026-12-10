<script lang="ts">
  import PersonPage from './PersonPage.svelte'
  import { AppWindow, ArrowUp, CircleAlert, ExternalLink, LoaderCircle, SquarePen, Star, X } from '@lucide/svelte'
  import { Dialog } from 'bits-ui'
  import { tick } from 'svelte'
  import { splitQuestion } from '../format'
  import { editorName, orderedOptions, projectOf, type Pico } from '../pico.svelte'
  import Checks from './Checks.svelte'
  import Facts from './Facts.svelte'
  import Linked from './Linked.svelte'
  import Markdown from './Markdown.svelte'
  import type { ArtifactText } from '../api/types/ArtifactText'
  import { describe } from '../api/client'
  import ProjectChip from './ProjectChip.svelte'
  import RefChip from './RefChip.svelte'
  import type { HistoryDetail } from '../api/types/HistoryDetail'
  import type { Thread } from '../api/types/Thread'
  import ThreadEntries from './ThreadEntries.svelte'
  import { ago, basename } from '../format'

  const TEXT_FILE = /\.(txt|md|markdown|log|json|ya?ml|toml|csv|tsv|xml|html?|css|[cm]?[jt]sx?|svelte|swift|rs|py|rb|go|java|kt|c|h|cpp|hpp|sh|zsh|sql|ini|conf|env)$/i
  function fileSize(n: number): string {
    return n < 1024 ? `${n} B` : n < 1024 * 1024 ? `${Math.round(n / 1024)} kB` : `${(n / 1024 / 1024).toFixed(1)} MB`
  }

  // The reader: one panel in the middle, over everything, for reading something in full (a next
  // step's whole proposal, a question's explanation, a card's facts or checks), so cards stay
  // short instead of unfolding into each other.
  let { pico, onopen }: { pico: Pico; onopen: (url: string) => void } = $props()

  const r = $derived(pico.reading)
  let doc = $state<ArtifactText | null>(null)
  let docError = $state<string | null>(null)
  const note = $derived(r?.kind === 'step' ? pico.brief.cards.find((c) => c.id === r.cardId) : undefined)
  const step = $derived(r?.kind === 'step' ? note?.actions[r.index] : undefined)
  // A decision's chat: the decision as the brief has it now (with the latest answers).
  const decision = $derived(
    r?.kind === 'chat' || r?.kind === 'choice'
      ? pico.brief.needs_you.find((d) => d.decision_id === r.decisionId)
      : undefined,
  )
  const choice = $derived(r?.kind === 'choice' ? decision?.choices.find((c) => c.option === r.option) : undefined)
  const project = $derived(
    note ? projectOf({ kind: 'note', note }) : decision ? projectOf({ kind: 'decision', decision }) : null,
  )
  const title = $derived(
    r === null
      ? ''
      : r.kind === 'step'
        ? (step?.label ?? 'This step is gone')
        : r.kind === 'chat'
          ? decision
            ? splitQuestion(decision.question).title
            : 'This is decided'
          : r.kind === 'choice'
            ? r.option
            : r.kind === 'artifact'
              ? (doc?.title ?? r.title)
              : r.title,
  )
  const done = $derived(r?.kind === 'step' && note ? pico.acted.includes(`${note.id}:${r.index}`) : false)
  const why = $derived(
    decision ? [splitQuestion(decision.question).rest, decision.context].filter(Boolean).join('\n\n') || null : null,
  )

  // A file attached to the prompt: shown as it is, as Quick Look would (an image, text, a PDF, a
  // video or a recording); anything else says what it is.
  const attached = $derived(r?.kind === 'file' ? pico.attachments.find((a) => a.key === r.key) : undefined)
  const fileKind = $derived.by(() => {
    const a = attached
    if (!a) return null
    const t = a.type
    if (t.startsWith('image/')) return 'image'
    if (t === 'application/pdf' || /\.pdf$/i.test(a.name)) return 'pdf'
    if (t.startsWith('video/')) return 'video'
    if (t.startsWith('audio/')) return 'audio'
    if (t.startsWith('text/') || /json|xml|yaml|javascript|typescript|toml|csv|x-sh/.test(t) || TEXT_FILE.test(a.name)) return 'text'
    return 'other'
  })
  let fileUrl = $state<string | null>(null)
  let fileText = $state<string | null>(null)
  $effect(() => {
    const a = attached
    fileText = null
    if (!a?.file) {
      fileUrl = null
      return
    }
    const url = typeof URL.createObjectURL === 'function' ? URL.createObjectURL(a.file) : null
    fileUrl = url
    if (fileKind === 'text') {
      // Only so much: a long log shows its start.
      void a.file
        .slice(0, 512 * 1024)
        .text()
        .then((t) => {
          if (attached === a) fileText = t
        })
    }
    return () => {
      if (url) URL.revokeObjectURL(url)
    }
  })

  // An artifact: loaded when opened.
  $effect(() => {
    if (r?.kind !== 'artifact') return
    const { cardId, index } = r
    doc = null
    docError = null
    let gone = false
    pico.artifact(cardId, index).then(
      (d) => {
        if (!gone) doc = d
      },
      (e: unknown) => {
        if (!gone) docError = describe(e)
      },
    )
    return () => {
      gone = true
    }
  })
  // Something from history: loaded when opened.
  // A task: found in the brief as it changes; its steps fetched, and again every few seconds while
  // it's at work.
  const taskOf = (id: number) => [...pico.brief.in_progress, ...pico.brief.blocked, ...pico.brief.done].find((t) => t.task_id === id)
  const watched = $derived(r?.kind === 'task' ? taskOf(r.taskId) : undefined)
  const related = $derived(
    watched
      ? [...pico.brief.in_progress, ...pico.brief.blocked, ...pico.brief.done].filter(
          (t) => t.situation_id === watched.situation_id && t.task_id !== watched.task_id,
        )
      : [],
  )
  const working = $derived(watched?.status === 'running' || watched?.status === 'starting')
  let steps = $state<string[] | null>(null)
  let stepsError = $state<string | null>(null)
  $effect(() => {
    if (r?.kind !== 'task') return
    const id = r.taskId
    const live = working
    steps = null
    stepsError = null
    let gone = false
    const load = () =>
      pico.api.taskSteps(id).then(
        (s) => {
          if (!gone) steps = s
        },
        (e: unknown) => {
          if (!gone) stepsError = describe(e)
        },
      )
    void load()
    const every = live ? setInterval(() => void load(), 4000) : null
    return () => {
      gone = true
      if (every) clearInterval(every)
    }
  })

  let entry = $state<HistoryDetail | null>(null)
  let entryError = $state<string | null>(null)
  $effect(() => {
    if (r?.kind !== 'history') return
    const key = r.key
    entry = null
    entryError = null
    let gone = false
    pico.api.historyDetail(key).then(
      (d) => {
        if (!gone) entry = d
      },
      (e: unknown) => {
        if (!gone) entryError = describe(e)
      },
    )
    return () => {
      gone = true
    }
  })

  // A thread, refreshed as the brief changes (a card in it was handled, its work moved on).
  let loaded = $state<{ key: string; thread: Thread } | null>(null)
  /** The thread asked for, once it's here (never the one before it while the next loads). */
  const shownThread = $derived(r?.kind === 'thread' && loaded?.key === r.key ? loaded.thread : null)
  let threadError = $state<string | null>(null)
  $effect(() => {
    if (r?.kind !== 'thread') return
    const key = r.key
    void pico.brief
    threadError = null
    let gone = false
    pico.api.thread(key).then(
      (t) => {
        if (!gone) loaded = { key, thread: t }
      },
      (e: unknown) => {
        if (!gone) threadError = describe(e)
      },
    )
    return () => {
      gone = true
    }
  })

  /** The file it is, when it's one: to open in your editor (shown or not: too big, not text).
   * Never one Pico keeps secret. */
  const filePath = $derived.by(() => {
    if (r?.kind !== 'artifact' || docError?.includes('secrets are kept')) return null
    const card = pico.brief.cards.find((c) => c.id === r.cardId)
    return doc?.path ?? card?.artifacts[r.index]?.path ?? null
  })
  const editor = $derived(pico.editor && pico.host.openInEditor ? editorName(pico.editor) : null)

  /** Markdown, unless it's a file that clearly isn't. A .txt keeps its line breaks. */
  const prose = $derived(!doc?.path || /\.(md|markdown|txt)$/i.test(doc.path))
  const plainText = $derived(!!doc?.path && /\.txt$/i.test(doc.path))

  let question = $state('')
  /** What you just asked, shown until the decision comes back with it. */
  let sending: string | null = $state(null)
  /** How many questions the decision had when you asked. */
  let sentFrom = 0
  let input: HTMLInputElement | undefined = $state()
  /** What you're reading: focused when it opens, so the keys scroll it. */
  let body: HTMLDivElement | undefined = $state()
  let thread: HTMLElement | undefined = $state()

  async function ask(e: SubmitEvent) {
    e.preventDefault()
    const text = question.trim()
    if (!decision || !text || sending !== null) return
    sending = text
    sentFrom = decision.asked.length
    question = ''
    if (!(await pico.ask(decision, text, 'text'))) {
      question = text
      sending = null
    }
  }

  $effect(() => {
    if (sending !== null && (decision?.asked.length ?? 0) > sentFrom) sending = null
  })

  /** Decide from the chat: it closes, and the card goes. */
  /** The nearest list around `el` that scrolls. */
  function scroller(el: Element): HTMLElement | null {
    for (let p = el.parentElement; p; p = p.parentElement) {
      const y = getComputedStyle(p).overflowY
      if (y === 'auto' || y === 'scroll') return p
    }
    return null
  }

  function choose(option: string, n: number) {
    if (!decision) return
    const card = decision
    pico.closeReader()
    void pico.answer(card, option, 'mouse', n)
  }

  // The newest answer stays in view.
  $effect(() => {
    void decision?.asked.map((a) => a.answer ?? a.error)
    void sending
    // Its own list scrolls, nothing that holds it (scrollIntoView moved the island's frame too).
    void tick().then(() => {
      const last = thread?.lastElementChild
      const list = last ? scroller(last) : null
      if (!last || !list) return
      const at = last.getBoundingClientRect()
      const view = list.getBoundingClientRect()
      if (at.bottom > view.bottom) list.scrollBy({ top: at.bottom - view.bottom })
      else if (at.top < view.top) list.scrollBy({ top: at.top - view.top })
    })
  })

  function start() {
    if (r?.kind !== 'step' || !note) return
    const [card, index] = [note, r.index]
    pico.closeReader()
    void pico.act(card, index, 'mouse')
  }
</script>

<Dialog.Root open={r !== null} onOpenChange={(open) => (open ? null : pico.closeReader())}>
  <Dialog.Portal>
    <Dialog.Overlay class="reader-overlay" />
    <Dialog.Content
      class="reader"
      aria-describedby={undefined}
      onOpenAutoFocus={(e) => {
        // In a chat, you're there to type; otherwise on what you're reading (the keys scroll it),
        // not on Close.
        e.preventDefault()
        if (r?.kind === 'chat') input?.focus()
        else body?.focus()
      }}
      onkeydown={(e) => {
        // A file's preview closes with Space too, as Quick Look does.
        if (r?.kind === 'file' && e.key === ' ' && !(e.target as Element).closest('video, audio')) {
          e.preventDefault()
          pico.closeReader()
        }
      }}
      onEscapeKeydown={(e) => {
        // Esc closes the reader only, not the card or the panel behind it.
        e.preventDefault()
        pico.closeReader()
      }}
    >
      <header>
        {#if project}<ProjectChip name={project} />{/if}
        <Dialog.Title class="reader-title">{title}</Dialog.Title>
        {#if r?.kind === 'artifact' && doc && prose && pico.host.readWindow}
          <!-- To keep it open beside your work. -->
          <button
            type="button"
            class="reader-close"
            aria-label="Open in its own window"
            title="Open in its own window"
            onclick={() => r?.kind === 'artifact' && pico.host.readWindow?.(r.cardId, r.index, doc?.title ?? r.title)}
            ><AppWindow size={14} /></button
          >
        {/if}
        {#if filePath && editor}
          <button
            type="button"
            class="reader-close"
            aria-label="Open in {editor}"
            title="Open in {editor}"
            onclick={() => filePath && void pico.openInEditor(filePath, 'mouse')}><SquarePen size={14} /></button
          >
        {/if}
        <Dialog.Close class="reader-close" aria-label="Close"><X size={14} /></Dialog.Close>
      </header>
      <div class="reader-body" bind:this={body} tabindex="-1">
        {#if r?.kind === 'step' && step}
          {#if note}<p class="from">from “{note.title}”</p>{/if}
          {#if step.detail}<p class="lede"><Linked text={step.detail} {onopen} /></p>{/if}
          {#if step.instructions}
            <h3>What it will do</h3>
            <div class="instructions"><Markdown text={step.instructions} {onopen} compact /></div>
          {/if}
          {#if step.url}
            <a
              class="link"
              href={step.url}
              onclick={(e) => {
                e.preventDefault()
                onopen(step.url ?? '')
              }}>{step.url.replace(/^https?:\/\//, '')} <ExternalLink size={11} /></a
            >
          {/if}
        {:else if r?.kind === 'artifact'}
          {#if doc}
            {#if doc.path}<p class="from">{doc.path}</p>{/if}
            {#if prose}<Markdown text={doc.text} {onopen} {title} breaks={plainText} />{:else}<pre
                class="file">{doc.text}</pre>{/if}
          {:else if docError}
            <p class="lede failed" role="alert">{docError}</p>
            {#if filePath && editor}
              <!-- Too big or not text to show here: your editor can. -->
              <button type="button" class="open-in" onclick={() => filePath && void pico.openInEditor(filePath, 'mouse')}
                ><SquarePen size={13} /> Open it in {editor}</button
              >
            {/if}
          {:else}
            <p class="lede pending"><LoaderCircle size={12} /> opening…</p>
          {/if}
        {:else if r?.kind === 'choice'}
          {#if decision && choice}
            <p class="from">for “{splitQuestion(decision.question).title}”</p>
            <p class="lede"><Linked text={choice.does} {onopen} /></p>
            {#if choice.option === decision.recommendation}
              <p class="pick">
                <span class="icon"><Star size={12} /></span> Recommended{#if decision.recommendation_reason}: <Linked
                    text={decision.recommendation_reason}
                    {onopen}
                  />{/if}
              </p>
            {/if}
            {#if choice.pros.length > 0}
              <h3>Pros</h3>
              <ul class="weigh pros">
                {#each choice.pros as p, i (i)}<li><Linked text={p} {onopen} /></li>{/each}
              </ul>
            {/if}
            {#if choice.cons.length > 0}
              <h3>Cons</h3>
              <ul class="weigh cons">
                {#each choice.cons as c, i (i)}<li><Linked text={c} {onopen} /></li>{/each}
              </ul>
            {/if}
            <p class="undo">
              {#if choice.one_way}<span class="icon one-way"><CircleAlert size={12} /></span> Can't easily be undone.{:else}Can
                be undone.{/if}
            </p>
          {:else}
            <p class="lede">It was decided elsewhere.</p>
          {/if}
        {:else if r?.kind === 'chat'}
          {#if decision}
            {#if why}<p class="lede why"><Linked text={why} {onopen} /></p>{/if}
            <ol class="thread" aria-label="Questions and answers" bind:this={thread}>
              {#each decision.asked as a, i (i)}
                <li class="q">{a.question}</li>
                {#if a.answer}
                  <li class="a"><Markdown text={a.answer} {onopen} compact /></li>
                {:else if a.error}
                  <li class="a failed">{a.error}</li>
                {:else}
                  <li class="a pending"><LoaderCircle size={12} /> looking into it…</li>
                {/if}
              {/each}
              {#if sending}<li class="q">{sending}</li>{/if}
            </ol>
            <form class="ask" onsubmit={ask}>
              <input
                bind:this={input}
                bind:value={question}
                aria-label="Ask about this decision"
                placeholder={decision.asked.length ? 'Ask more…' : 'Ask anything about it: what it means, what it costs, why…'}
                autocomplete="off"
                spellcheck="false"
              />
              <button type="submit" class="send" aria-label="Ask" title="Ask (Return)" disabled={!question.trim()}
                ><ArrowUp size={14} /></button
              >
            </form>
            {#if pico.error}<p class="error" role="alert">{pico.error}</p>{/if}
          {:else}
            <p class="lede">It was decided elsewhere, so there's nothing left to ask.</p>
          {/if}
        {:else if r?.kind === 'task'}
          {#if watched}
            <p class="from">
              {watched.status.replace('_', ' ')} · {[basename(watched.repo), watched.branch].filter(Boolean).join(' · ')} ·
              {working && watched.started_at ? `for ${ago(watched.started_at, Date.now())}` : `${ago(watched.last_activity_at, Date.now())} ago`}
            </p>
            {#if watched.summary}<p class="lede"><Linked text={watched.summary} {onopen} /></p>{/if}
            {#if watched.blocker}<p class="lede failed">{watched.blocker}</p>{/if}
            {#if watched.proof}<p class="lede"><Linked text={watched.proof} {onopen} /></p>{/if}
            {#if related.length > 0}
              <h3>Its thread</h3>
              <ul class="tasks">
                {#each related as t (t.task_id)}
                  <li>
                    <button type="button" class="link" onclick={() => pico.read({ kind: 'task', taskId: t.task_id, title: t.title }, 'mouse')}
                      >{t.title}</button
                    >
                    <span class="dim">{t.status.replace('_', ' ')}</span>
                  </li>
                {/each}
              </ul>
            {/if}
            <h3>{working ? 'What it has done so far' : 'What it did'}</h3>
            {#if steps && steps.length > 0}
              <pre class="steps">{steps.join('\n')}</pre>
            {:else if stepsError}
              <p class="lede failed" role="alert">{stepsError}</p>
            {:else if steps}
              <p class="lede">Nothing yet.</p>
            {:else}
              <p class="lede pending"><LoaderCircle size={12} /> opening…</p>
            {/if}
          {:else}
            <p class="lede">This task isn't in the brief any more; its history has it.</p>
          {/if}
        {:else if r?.kind === 'history'}
          {#if entry}
            {@const c = entry.card}
            {@const d = entry.decision}
            <p class="from">{entry.item.outcome} · {ago(entry.item.at, Date.now())} ago</p>
            {#if c}
              {#if c.refs.length > 0}
                <div class="refs">{#each c.refs as ref (ref.url ?? ref.id)}<RefChip {ref} {onopen} />{/each}</div>
              {/if}
              {#if c.body}<p class="lede"><Linked text={c.body} {onopen} /></p>{/if}
              {#if c.reply}
                <h3>{c.reply.sent_at ? 'Sent' : 'Drafted'} to {c.reply.to}</h3>
                {#if c.reply.said}<blockquote class="said"><Linked text={c.reply.said} {onopen} /></blockquote>{/if}
                <p class="sent"><Linked text={c.reply.draft} {onopen} /></p>
              {/if}
              {#if c.facts.length > 0}<h3>Details</h3><Facts facts={c.facts} />{/if}
              {#if c.checks.length > 0}<h3>Checks</h3><Checks checks={c.checks} open {onopen} />{/if}
              {#if c.artifacts.length > 0}
                <h3>What it made</h3>
                <ul class="made">
                  {#each c.artifacts as a, i (i)}
                    <li>
                      <button
                        type="button"
                        class="open-in"
                        onclick={() =>
                          a.url && !a.text && !a.path
                            ? onopen(a.url)
                            : pico.read({ kind: 'artifact', cardId: c.id, index: i, title: a.title }, 'mouse')}
                        >{a.title}</button
                      >
                    </li>
                  {/each}
                </ul>
              {/if}
              {#if c.links.length > 0}
                <h3>Links</h3>
                <p class="lede">{#each c.links as l, i (i)}<Linked text={l} {onopen} />{' '}{/each}</p>
              {/if}
            {/if}
            {#if d}
              <h3>{d.question}</h3>
              {#if d.context}<Markdown text={d.context} {onopen} compact />{/if}
              <ul class="decided">
                {#each d.choices.length > 0 ? d.choices.map((x) => x.option) : d.options as option (option)}
                  {@const does = d.choices.find((x) => x.option === option)?.does}
                  <li class:chosen={option === d.answer}>
                    <span class="option">{option}</span>{#if option === d.answer}<span class="pick"> · chosen</span>{/if}
                    {#if does}<span class="does">{does}</span>{/if}
                  </li>
                {/each}
              </ul>
              {#if d.answer && !d.choices.some((x) => x.option === d.answer) && !d.options.includes(d.answer)}
                <p class="lede">Answered: <Linked text={d.answer} {onopen} /></p>
              {/if}
              {#each d.asked as a, i (i)}
                <p class="asked"><strong>{a.question}</strong></p>
                {#if a.answer}<Markdown text={a.answer} {onopen} compact />{/if}
              {/each}
            {/if}
            {#if entry.steps.length > 0}
              <h3>What the work did</h3>
              <pre class="steps">{entry.steps.join('\n')}</pre>
            {/if}
          {:else if entryError}
            <p class="lede failed" role="alert">{entryError}</p>
          {:else}
            <p class="lede pending"><LoaderCircle size={12} /> opening…</p>
          {/if}
        {:else if r?.kind === 'thread'}
          {#if shownThread}
            {@const t = shownThread.summary}
            <p class="from">
              {t.state === 'needs_you' ? 'needs you' : t.state} ·{#if t.with}{' '}with {t.with} ·{/if}
              started {ago(t.started_at, Date.now()) === 'now' ? 'just now' : `${ago(t.started_at, Date.now())} ago`}
            </p>
            <ThreadEntries
              entries={shownThread.entries}
              current={/^[cd]\d/.test(r.key) ? r.key : null}
              now={Date.now()}
              onopenkey={(key, title) => pico.openKey(key, title, 'mouse')}
              {onopen}
            />
          {:else if threadError}
            <p class="lede failed" role="alert">{threadError}</p>
          {:else}
            <p class="lede pending"><LoaderCircle size={12} /> opening…</p>
          {/if}
        {:else if r?.kind === 'file'}
          {#if !attached}
            <p class="lede">It's no longer attached.</p>
          {:else if fileKind === 'image' && (attached.preview ?? fileUrl)}
            <img class="file-image" src={attached.preview ?? fileUrl} alt={attached.name} />
          {:else if fileKind === 'pdf' && fileUrl}
            <iframe class="file-frame" src={fileUrl} title={attached.name}></iframe>
          {:else if fileKind === 'video' && fileUrl}
            <!-- svelte-ignore a11y_media_has_caption -->
            <video class="file-image" src={fileUrl} controls></video>
          {:else if fileKind === 'audio' && fileUrl}
            <audio src={fileUrl} controls></audio>
          {:else if fileKind === 'text'}
            {#if fileText === null}<p class="lede pending"><LoaderCircle size={12} /> opening…</p>{:else}<pre class="text">{fileText}</pre>{/if}
          {:else}
            <p class="lede">No preview for this kind of file.</p>
          {/if}
          {#if attached}<p class="file-about">{attached.name} · {fileSize(attached.size)}</p>{/if}
        {:else if r?.kind === 'person'}
          {@const person = pico.directory.find((p) => p.id === r.id)}
          {#if person}<PersonPage {pico} {person} {onopen} />{:else}<p class="lede">Pico doesn't know them any more.</p>{/if}
        {:else if r?.kind === 'text'}
          <pre class="text"><Linked text={r.text} {onopen} /></pre>
        {:else if r?.kind === 'facts'}
          <Facts facts={r.facts} />
        {:else if r?.kind === 'checks'}
          <Checks checks={r.checks} open {onopen} />
        {/if}
      </div>
      {#if r?.kind === 'choice' && decision && choice}
        <footer>
          <Dialog.Close class="reader-button">close</Dialog.Close>
          <button
            type="button"
            class="reader-button primary"
            onclick={() => choose(choice.option, orderedOptions(decision).indexOf(choice.option) + 1)}
            >{choice.option}</button
          >
        </footer>
      {/if}
      {#if r?.kind === 'chat' && decision}
        <footer class="decide">
          <span class="label">decide</span>
          {#each orderedOptions(decision) as option, i (option)}
            <button
              type="button"
              class="reader-button"
              class:primary={option === decision.recommendation}
              onclick={() => choose(option, i + 1)}
              >{#if option === decision.recommendation}<Star size={11} />{/if}{option}</button
            >
          {/each}
        </footer>
      {/if}
      {#if r?.kind === 'step' && step && (step.instructions || step.continue_on !== undefined)}
        <footer>
          <Dialog.Close class="reader-button">close</Dialog.Close>
          <button type="button" class="reader-button primary" disabled={done} onclick={start}>
            {done ? 'started' : step.label}
          </button>
        </footer>
      {/if}
    </Dialog.Content>
  </Dialog.Portal>
</Dialog.Root>

<style>
  :global(.reader-overlay) {
    position: fixed;
    inset: 0;
    background: var(--overlay);
  }
  /* The desktop window is the panel: dim it to its rounded corners, not past them. */
  :global(html.desktop .reader-overlay) {
    border-radius: var(--radius);
  }
  :global(.reader) {
    position: fixed;
    left: 50%;
    top: 50%;
    transform: translate(-50%, -50%);
    display: flex;
    flex-direction: column;
    width: min(600px, calc(100vw - 32px));
    max-height: calc(100vh - 32px);
    background: var(--panel);
    border: 1px solid var(--border-strong);
    border-radius: var(--radius);
    box-shadow: 0 12px 40px var(--shadow);
    color: var(--text);
    font: 13px/1.5 var(--sans);
  }
  header {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 12px 14px 8px;
  }
  :global(.reader-title) {
    flex: 1;
    min-width: 0;
    margin: 0;
    font: 600 14px/1.4 var(--sans);
  }
  :global(.reader-close) {
    display: inline-flex;
    margin: -4px -4px -4px 0;
    padding: 7px;
    border: 0;
    border-radius: 8px;
    background: none;
    color: var(--dim);
  }
  :global(.reader-close:hover) {
    color: var(--text);
    background: var(--hover);
  }
  .reader-body {
    overflow: auto;
    padding: 0 14px 14px;
    outline: none;
  }
  .from {
    margin: 0 0 8px;
    color: var(--dim);
    font: 11px var(--sans);
  }
  .lede {
    margin: 0 0 12px;
  }
  h3 {
    margin: 0 0 4px;
    color: var(--dim);
    font: 500 11px var(--sans);
  }
  pre {
    margin: 0;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
    color: var(--muted);
    font: 13px/1.55 var(--sans);
  }
  /* A file that isn't prose (code, JSON, a log): monospace, as written. */
  pre.file {
    color: var(--text);
    font: 12px/1.55 var(--mono);
  }
  /* Prose kept as written (a long question's points, line by line): not code, so not monospace. */
  pre.text {
    color: var(--text);
    font: 13px/1.5 var(--sans);
  }
  .link {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    margin-top: 10px;
  }
  .why {
    color: var(--muted);
    white-space: pre-wrap;
  }
  .lede.failed {
    color: var(--red);
  }
  .lede.pending {
    display: flex;
    align-items: center;
    gap: 6px;
    color: var(--dim);
  }
  .pick,
  .undo {
    display: flex;
    align-items: center;
    gap: 6px;
    margin: 0 0 12px;
    color: var(--muted);
    font: 12px var(--sans);
  }
  .icon {
    display: inline-flex;
    color: var(--accent);
  }
  .icon.one-way {
    color: var(--yellow);
  }
  .weigh {
    margin: 0 0 10px;
    padding: 0;
    list-style: none;
    font: 12px/1.6 var(--sans);
  }
  .weigh li::before {
    display: inline-block;
    width: 14px;
  }
  .weigh.pros li::before {
    content: '+';
    color: var(--green);
  }
  .weigh.cons li::before {
    content: '−';
    color: var(--red);
  }
  .undo {
    margin: 4px 0 0;
  }
  /* The chat: your questions on the right, answers under them. */
  .tasks {
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .tasks li {
    display: flex;
    gap: 1ch;
    align-items: baseline;
  }
  .tasks .dim {
    color: var(--dim);
    font-size: 12px;
  }
  .thread {
    display: flex;
    flex-direction: column;
    gap: 6px;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .thread .q {
    align-self: flex-end;
    max-width: 85%;
    padding: 4px 10px;
    border-radius: 10px;
    background: var(--hover);
    font: 12px/1.45 var(--sans);
  }
  .thread .a {
    max-width: 92%;
    overflow-wrap: anywhere;
  }
  .thread .pending,
  .thread .failed {
    display: flex;
    align-items: center;
    gap: 6px;
    color: var(--dim);
    font: 12px var(--sans);
  }
  .thread .failed {
    color: var(--red);
  }
  .ask {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-top: 12px;
  }
  .ask .send {
    flex: none;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 28px;
    height: 28px;
    padding: 0;
    border: 0;
    border-radius: 999px;
    background: var(--text);
    color: var(--panel);
  }
  .ask .send:hover:not(:disabled) {
    background: color-mix(in srgb, var(--text) 82%, var(--panel));
  }
  .ask .send:disabled {
    background: var(--hover);
    color: var(--dim);
  }
  .refs {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    margin: 0 0 8px;
  }
  .said {
    margin: 0 0 6px;
    padding: 4px 10px;
    border-left: 2px solid var(--border-strong);
    color: var(--muted);
    white-space: pre-wrap;
  }
  .sent {
    margin: 0 0 8px;
    white-space: pre-wrap;
  }
  .made,
  .decided {
    margin: 0 0 8px;
    padding: 0;
    list-style: none;
    display: grid;
    gap: 6px;
  }
  .decided li {
    display: grid;
    padding: 6px 10px;
    border: 1px solid var(--border);
    border-radius: 8px;
  }
  .decided li.chosen {
    border-color: var(--border-strong);
  }
  .decided .option {
    font-weight: 500;
  }
  .decided .pick {
    color: var(--green);
  }
  .decided .does {
    color: var(--muted);
  }
  .asked {
    margin: 10px 0 2px;
  }
  .steps {
    margin: 0;
    padding: 8px 10px;
    border-radius: 8px;
    background: var(--tint, var(--hover));
    font: 11px/1.5 var(--mono);
    white-space: pre-wrap;
    overflow-wrap: anywhere;
    max-height: 320px;
    overflow: auto;
  }
  .open-in {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    margin-top: 4px;
    padding: 6px 12px;
    border: 1px solid var(--border-strong);
    border-radius: 999px;
    background: none;
    color: var(--text);
    font: 13px var(--sans);
  }
  .open-in:hover {
    background: var(--hover);
  }
  .error {
    margin: 6px 0 0;
    color: var(--red);
    font: 12px var(--sans);
  }
  .ask input {
    width: 100%;
    box-sizing: border-box;
    padding: 7px 10px;
    border: 1px solid var(--border-strong);
    border-radius: 8px;
    background: var(--raised);
    color: var(--text);
    font: 13px var(--sans);
    outline: none;
  }
  .ask input:focus {
    border-color: var(--dim);
  }
  footer.decide {
    flex-wrap: wrap;
    align-items: center;
  }
  footer.decide .label {
    margin-right: auto;
    color: var(--dim);
    font: 11px var(--sans);
  }
  footer {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
    padding: 10px 14px;
    border-top: 1px solid var(--border);
  }
  :global(.reader-button) {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    padding: 4px 12px;
    border: 1px solid var(--border-strong);
    border-radius: 6px;
    background: none;
    color: var(--muted);
    font: 12px var(--sans);
  }
  :global(.reader-button.primary) {
    border-color: var(--text);
    background: var(--text);
    color: var(--panel);
    font-weight: 600;
  }
  :global(.reader-button:hover:not(:disabled)) {
    border-color: var(--dim);
    color: var(--text);
    background: var(--hover);
  }
  :global(.reader-button.primary:hover:not(:disabled)) {
    border-color: var(--text);
    background: color-mix(in srgb, var(--text) 82%, var(--panel));
    color: var(--panel);
  }
  :global(.reader-button:disabled) {
    opacity: 0.5;
    cursor: default;
  }
  .file-image {
    display: block;
    max-width: 100%;
    max-height: 70vh;
    margin: 0 auto;
    border-radius: 6px;
  }
  .file-frame {
    width: 100%;
    height: 70vh;
    border: 0;
    border-radius: 6px;
    background: white;
  }
  .file-about {
    margin: 10px 0 0;
    color: var(--dim);
    font: 11px var(--sans);
  }
</style>
