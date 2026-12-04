<script lang="ts">
  import { CircleCheck, CircleX, ExternalLink, FileText, TriangleAlert } from '@lucide/svelte'
  import type { Card } from '../api/types/Card'
  import { ago } from '../format'
  import { shownLinks, shownSteps, type Reading } from '../monism.svelte'
  import Linked from './Linked.svelte'
  import Options, { type Option } from './Options.svelte'
  import DismissChoices from './DismissChoices.svelte'
  import NewMark from './NewMark.svelte'
  import ProjectChip from './ProjectChip.svelte'
  import RefChip from './RefChip.svelte'
  import SourceChip from './SourceChip.svelte'
  import VisualBlock from './VisualBlock.svelte'

  // A card the lead or a rule put up: a headline; checks and details one click away; then what
  // you can do about it, recommended first.
  let {
    note,
    project,
    space = null,
    selected,
    fresh = false,
    now,
    acted,
    onselect,
    onact,
    onreply,
    ondismiss,
    onlater,
    onopen,
    onread,
    onsend,
  }: {
    note: Card
    /** The chip to show (none when the group already says it). */
    project: string | null
    /** What its project is part of (`Amplified`). */
    space?: string | null
    selected: boolean
    /** Never opened: it says so. */
    fresh?: boolean
    now: number
    /** Indexes of next steps already started from here. */
    acted: number[]
    onselect: () => void
    onact: (index: number) => void
    onreply: () => void
    /** Put it away; `why` is what monism learns from. */
    ondismiss: (why?: string) => void
    /** Put it off: it comes back at `at`. */
    onlater: (at: Date) => void
    onopen: (url: string) => void
    /** Open something in the reader. */
    onread: (reading: Reading) => void
    /** Send its drafted reply, as you've left it. */
    onsend: (text: string) => void
  } = $props()

  // A reply drafted for you (Slack): yours to change before it goes.
  const reply = $derived(note.reply)
  let draft = $state('')
  let edited = false
  $effect(() => {
    // A fresh draft from the lead replaces this one, unless you've started changing it.
    const fresh = reply?.draft ?? ''
    if (!edited) draft = fresh
  })
  let box: HTMLTextAreaElement | undefined = $state()
  $effect(() => {
    void draft
    if (box) {
      box.style.height = 'auto'
      box.style.height = `${box.scrollHeight}px`
    }
  })

  const failed = $derived(note.checks.filter((c) => c.status === 'fail').length)
  const passed = $derived(note.checks.filter((c) => c.status === 'pass').length)
  // Steps that only open a PR or issue whose chip is right there are left out.
  const steps = $derived(shownSteps(note).map((i) => ({ step: note.actions[i]!, i })))
  const links = $derived(shownLinks(note))
  // The first step nothing has done yet is the one to pick, when there's a choice.
  const open = $derived(steps.filter(({ step, i }) => !acted.includes(i) && !step.taken).map(({ i }) => i))
  const pick = $derived(open.length > 1 ? open[0] : -1)
  /** "t7 did this 9h ago, after this card went up." */
  const takenBy = (step: Card['actions'][number]) =>
    step.taken &&
    (step.taken.status === 'done'
      ? `Already done ${ago(step.taken.at, now)} ago, after this card went up`
      : 'Already being done')
  // With a reply to send and work to start (someone handed you a problem), both in one tap.
  const first = $derived(reply ? steps.find(({ step, i }) => open.includes(i) && !!step.instructions) : undefined)
  const to = $derived(reply ? `${reply.to}${reply.place === 'DM' ? '' : ` in ${reply.place}`}` : '')
  const said = $derived(draft.trim().split('\n')[0]!.slice(0, 60) + (draft.trim().length > 60 ? '…' : ''))
  let choosing = $state(false)
  // Finished work: Done is what you'd do, and comes first; what's left of it is still there.
  const finished = $derived(note.tone === 'done' && !reply)
  const done = $derived<Option>({
    label: 'Done',
    detail: finished ? 'it’s finished: put it away' : undefined,
    recommended: finished,
    quiet: !finished,
    keys: ['mod', 'backspace'],
    onpick: () => ondismiss(),
  })
  const options = $derived<Option[]>([
    ...(finished ? [done] : []),
    ...(reply && first
      ? [
          {
            label: `Send and ${first.step.label.charAt(0).toLowerCase()}${first.step.label.slice(1)}`,
            detail: `“${said}” to ${to}, then start it`,
            recommended: true,
            onpick: () => {
              onact(first.i)
              onsend(draft)
            },
          },
        ]
      : []),
    ...(reply
      ? [
          {
            label: 'Send',
            detail: `as you, to ${to}`,
            recommended: !first,
            hint: 'in the reply,',
            keys: ['mod', 'enter'],
            together: true,
            last: true,
            onpick: () => onsend(draft),
          },
          ...(reply.url ? [{ label: 'Open in Slack', link: true, onpick: () => onopen(reply.url ?? '') }] : []),
        ]
      : []),
    ...steps.map(({ step, i }, n) => ({
      label: step.label,
      detail: step.detail ?? step.instructions?.split('\n')[0],
      recommended: i === pick && !first && !finished,
      link: !!step.url && !step.instructions,
      together: !(step.url && !step.instructions),
      done: acted.includes(i) || step.taken?.status === 'done',
      busy: !!step.taken && step.taken.status !== 'done',
      doneBy: takenBy(step) ?? undefined,
      keys: n < 9 ? ['mod', String(n + 1)] : undefined,
      onpick: () => onact(i),
      onread: step.instructions || step.detail ? () => onread({ kind: 'step', cardId: note.id, index: i }) : undefined,
    })),
    { label: 'Ask or reply…', quiet: true, hint: 'type, then', keys: ['mod', 'enter'], onpick: onreply },
    ...(finished ? [] : [done]),
    { label: 'Later, or not needed…', quiet: true, onpick: () => (choosing = !choosing) },
  ])
</script>

<!-- Keyboard selection is the panel's ↑↓; clicking selects too. -->
<!-- svelte-ignore a11y_click_events_have_key_events -->
<div
  class="cardbox"
  class:selected
  role="option"
  aria-selected={selected}
  tabindex="-1"
  data-testid="card"
  onclick={(e) => {
    // Its own buttons and links do their thing; anywhere else opens or closes it.
    if (!(e.target as Element).closest('button, a, input, textarea, label')) onselect()
  }}
>
  <div class="head">
    {#if note.priority === 'P0'}<span class="urgent" role="img" aria-label="urgent" title="Urgent"><TriangleAlert size={14} /></span>{/if}
    <span class="title">{note.title}</span>
    {#if !selected && note.checks.length > 0}
      {@const said = failed > 0 ? `${failed} of ${note.checks.length} checks failed` : `${passed} checks passed`}
      <span class="tally" class:fail={failed > 0} aria-label={said} title={said}>
        {#if failed > 0}<CircleX size={12} /> {failed}{:else}<CircleCheck size={12} /> {passed}{/if}
      </span>
    {/if}
    <!-- The task's number stays out of sight (it means nothing to you), in the tooltip. -->
    {#if !selected && note.artifacts.length > 0}
      <span class="tally reads" title="Something to read: {note.artifacts.map((a) => a.title).join(', ')}"
        ><FileText size={12} /></span
      >
    {/if}
    {#if fresh}<NewMark />{/if}
    <span class="meta" title={note.task_id === null ? undefined : `t${note.task_id}`}>{ago(note.updated_at, now)}</span>
  </div>
  <!-- Where it came from, its project and the PRs and issues it's about: under the title, so the
       title has the whole line. -->
  {#if note.source || project || space || note.refs.length > 0}
    <div class="pills">
      {#if note.source}<SourceChip source={note.source} {onopen} />{/if}
      {#if project || space}<ProjectChip name={project} {space} />{/if}
      {#each note.refs as r (r.url ?? r.id)}<RefChip ref={r} {onopen} />{/each}
    </div>
  {/if}
  {#if selected && note.origin}
    <div class="origin">came up in “{note.origin}”</div>
  {/if}
  {#if reply && !selected}
    <div class="body clamped"><Linked text={reply.said} {onopen} /></div>
  {:else if note.body}
    <div class="body" class:clamped={!selected}><Linked text={note.body} {onopen} /></div>
  {/if}

  {#if selected && reply}
    <div class="said">
      <div class="who">{reply.to} · {reply.place}</div>
      <div class="text"><Linked text={reply.said} {onopen} /></div>
    </div>
    {#if note.body}<div class="body"><Linked text={note.body} {onopen} /></div>{/if}
    <label class="draft">
      <span class="who">Your reply</span>
      <textarea
        bind:this={box}
        bind:value={draft}
        rows="1"
        spellcheck="true"
        aria-label="Your reply to {reply.to}"
        oninput={() => (edited = true)}
        onclick={(e) => e.stopPropagation()}
        onkeydown={(e) => {
          // Typing here is the reply: the panel's keys stay out of it. ⌘↵ sends; esc leaves it.
          if (e.key === 'Escape') {
            box?.blur()
            return
          }
          e.stopPropagation()
          if (e.key === 'Enter' && (e.metaKey || e.ctrlKey)) {
            e.preventDefault()
            onsend(draft)
          }
        }}
      ></textarea>
    </label>
  {/if}

  {#if selected}
    {#if note.artifacts.length > 0}
      <!-- What the work made for you to read comes first: that's where its findings are. -->
      <div class="section reads">
        {#each note.artifacts as a, i (i)}
          <button
            type="button"
            class="read-button"
            class:first={i === 0}
            title={a.url ?? a.path ?? a.title}
            onclick={(e) => {
              e.stopPropagation()
              if (a.url && !a.text && !a.path) onopen(a.url)
              else onread({ kind: 'artifact', cardId: note.id, index: i, title: a.title })
            }}
            >{#if a.url && !a.text && !a.path}<ExternalLink size={13} />{:else}<FileText size={13} />{/if}
            {a.title}</button
          >
        {/each}
      </div>
    {/if}
    {#if note.visual}
      <div class="section"><VisualBlock visual={note.visual} /></div>
    {/if}
    {#if note.checks.length > 0 || note.facts.length > 0}
      <div class="section more">
        {#if note.checks.length > 0}
          <button
            type="button"
            class="more-button"
            onclick={(e) => {
              e.stopPropagation()
              onread({ kind: 'checks', title: `Checks: ${note.title}`, checks: note.checks })
            }}
          >
            Checks
            {#if passed}<span class="count ok"><CircleCheck size={12} /> {passed}</span>{/if}
            {#if failed}<span class="count bad"><CircleX size={12} /> {failed}</span>{/if}
          </button>
        {/if}
        {#if note.facts.length > 0}
          <button
            type="button"
            class="more-button"
            onclick={(e) => {
              e.stopPropagation()
              onread({ kind: 'facts', title: note.title, facts: note.facts })
            }}>Details <span class="count">{note.facts.length} facts</span></button
          >
        {/if}
      </div>
    {/if}
    {#if links.length > 0}
      <div class="section links">
        {#each links as url (url)}
          <a
            href={url}
            onclick={(e) => {
              e.preventDefault()
              e.stopPropagation()
              onopen(url)
            }}>{url.replace(/^https?:\/\//, '')} <ExternalLink size={11} /></a
          >
        {/each}
      </div>
    {/if}
    <Options {options} />
    {#if choosing}
      <DismissChoices
        ondismiss={(why) => {
          choosing = false
          ondismiss(why)
        }}
        onlater={(at) => {
          choosing = false
          onlater(at)
        }}
        onclose={() => (choosing = false)}
      />
    {/if}
  {/if}
</div>

<style>
  .reads {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
  /* The same pill as Checks and Details; what to read first stands out by its icon only. */
  .read-button {
    box-sizing: border-box;
    display: inline-flex;
    align-items: center;
    gap: 6px;
    max-width: 100%;
    height: var(--pill-h);
    padding: 0 10px;
    border: 1px solid var(--border-strong);
    border-radius: 999px;
    background: none;
    color: var(--text);
    font: 12px var(--sans);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .read-button:hover {
    border-color: var(--dim);
    background: var(--hover);
  }
  .read-button :global(svg) {
    flex: none;
    color: var(--dim);
  }
  .read-button.first :global(svg) {
    color: var(--blue);
  }
  .tally.reads {
    color: var(--dim);
  }
  .said,
  .draft {
    display: grid;
    gap: 2px;
    margin-top: 8px;
  }
  .said {
    padding: 6px 10px;
    border-left: 2px solid var(--border-strong);
  }
  .said .text {
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }
  .who {
    color: var(--dim);
    font: 11px var(--sans);
  }
  .draft textarea {
    box-sizing: border-box;
    width: 100%;
    min-height: 34px;
    padding: 7px 10px;
    border: 1px solid var(--border-strong);
    border-radius: 8px;
    background: var(--panel);
    color: var(--text);
    font: 13px/1.45 var(--sans);
    resize: none;
    overflow: hidden;
    outline: none;
  }
  .draft textarea:focus {
    border-color: var(--dim);
  }
  .origin {
    margin-top: 2px;
    color: var(--dim);
    font: 11px var(--sans);
  }
  .links {
    display: flex;
    flex-wrap: wrap;
    gap: 4px 14px;
  }
  .links a {
    display: inline-flex;
    align-items: center;
    gap: 4px;
  }
</style>
