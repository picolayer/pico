<script lang="ts">
  import PersonPill from './PersonPill.svelte'
  import { tick, untrack } from 'svelte'
  import { Asterisk, CircleCheck, CircleX, ExternalLink, FileText, ShieldAlert, TriangleAlert } from '@lucide/svelte'
  import type { Card } from '../api/types/Card'
  import type { Suggestion } from '../api/types/Suggestion'
  import { mentionAt, withMention } from '../atmention'
  import { ago, selecting } from '../format'
  import { shownLinks, shownSteps, type Reading } from '../pico.svelte'
  import Linked from './Linked.svelte'
  import Mention from './Mention.svelte'
  import { mention, shortLink } from '../mentions'
  import LongText from './LongText.svelte'
  import Options, { type Option } from './Options.svelte'
  import DismissChoices from './DismissChoices.svelte'
  import NewMark from './NewMark.svelte'
  import PriorityIcon from './PriorityIcon.svelte'
  import type { PriorityIcon as PriorityIconKind } from '../priorities'
  import DevId from './DevId.svelte'
  import FeedbackBox from './FeedbackBox.svelte'
  import ProjectChip from './ProjectChip.svelte'
  import RefChip from './RefChip.svelte'
  import SourceChip from './SourceChip.svelte'
  import VisualBlock from './VisualBlock.svelte'
  import { keepReply, keptReply } from '../drafts'
  import { slackPlaces } from '../slacklink'

  // A card the lead or a rule put up: a headline; checks and details one click away; then what
  // you can do about it, recommended first.
  let {
    involved = [],
    note,
    project,
    space = null,
    selected,
    fresh = false,
    priority = null,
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
    onreact = () => {},
    suggest = async () => [],
    ondanger = () => {},
    onsafe = () => {},
    onadversary = () => {},
  }: {
    /** Who's in it (who sent it, who else is in its conversation, whom it names): pills. */
    involved?: string[]
    note: Card
    /** The chip to show (none when the group already says it). */
    project: string | null
    /** What its project is part of (`Amplified`). */
    space?: string | null
    selected: boolean
    /** Never opened: it says so. */
    fresh?: boolean
    /** Its priority's name and icon; none when its group says it. */
    priority?: { name: string; icon: PriorityIconKind } | null
    now: number
    /** Indexes of next steps already started from here. */
    acted: number[]
    onselect: () => void
    onact: (index: number) => void
    onreply: () => void
    /** Put it away; `why` is what Pico learns from. */
    ondismiss: (why?: string) => void
    /** Put it off: it comes back at `at`. */
    onlater: (at: Date) => void
    onopen: (url: string) => void
    /** Open something in the reader. */
    onread: (reading: Reading) => void
    /** Send its drafted reply, as you've left it. */
    onsend: (text: string) => void
    /** Answer the message with a reaction instead (`white_check_mark`). */
    onreact?: (emoji: string) => void
    /** Who `@sar` could be, to @mention in the reply (Slack's directory). */
    suggest?: (q: string) => Promise<Suggestion[]>
    /** You say it's an attack (it goes to quarantine), or that it isn't after all. */
    ondanger?: () => void
    onsafe?: () => void
    /** Treat who sent it as adversarial from now on: everything from them goes to quarantine. */
    onadversary?: () => void
  } = $props()

  /** A few people, then how many more. */
  const PEOPLE_SHOWN = 3
  const shownPeople = $derived(involved.slice(0, PEOPLE_SHOWN))
  const morePeople = $derived(Math.max(0, involved.length - PEOPLE_SHOWN))

  // @mentions in the reply, as in the prompt: who the `@name` being typed could be; ↑↓ choose,
  // Tab or Enter takes one (as "@Sara Lee", which Send makes a real mention), Escape closes.
  let people = $state<Suggestion[]>([])
  let chosen = $state(0)
  let typing: { start: number; end: number; query: string } | null = null
  let lookup: ReturnType<typeof setTimeout> | undefined
  let asked = 0
  function lookUp() {
    clearTimeout(lookup)
    typing = box && box.selectionStart === box.selectionEnd ? mentionAt(draft, box.selectionStart) : null
    if (!typing || typing.query.length < 2) {
      people = []
      return
    }
    const q = typing.query
    const ask = ++asked
    lookup = setTimeout(() => {
      suggest(q).then(
        (found) => {
          if (ask !== asked) return
          people = found.filter((s) => s.kind === 'person').slice(0, 6)
          chosen = 0
        },
        () => {},
      )
    }, 80)
  }
  async function takePerson(p: Suggestion) {
    if (!typing) return
    const next = withMention(draft, typing, p.label)
    draft = next.value
    edited = true
    keepReply(note.id, draft)
    people = []
    typing = null
    asked++
    await tick()
    box?.setSelectionRange(next.caret, next.caret)
  }

  // A reply drafted for you (Slack): yours to change before it goes. Your changes are kept as you
  // type (the app may quit before you send it).
  const reply = $derived(note.reply)
  // (A card's row is keyed by it: its id never changes under it.)
  const kept = keptReply(untrack(() => note.id))
  let draft = $state(kept ?? '')
  let edited = kept !== null
  $effect(() => {
    // A fresh draft from the lead replaces this one, unless you've started changing it. What you
    // sent it as comes back when you undo it, or it didn't go (from either device).
    const fresh = reply?.edited ?? reply?.draft ?? ''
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
  /** A new message in a channel is to the channel; a reply, to who wrote what it answers. */
  const channelPost = $derived(!!reply && reply.to === reply.place)
  /** Who said it and where, as Slack links (a DM with them; the conversation). */
  const places = $derived(note.source ? slackPlaces(note.source) : { person: null, place: null })
  /** Who said what the card's about (its Slack message). */
  const sender = $derived(note.source?.from ?? (reply && !channelPost ? reply.to : null))
  const to = $derived(
    // A DM or group DM is just who it's to: "to Adilbek and Ken".
    !reply ? '' : channelPost ? reply.place : `${reply.to}${reply.place.endsWith('DM') ? '' : ` in ${reply.place}`}`,
  )
  const said = $derived(draft.trim().split('\n')[0]!.slice(0, 60) + (draft.trim().length > 60 ? '…' : ''))
  /** It answers someone's message in Slack (not a new message): a reaction can answer it. */
  const reactable = $derived(!!reply && !channelPost && !!reply.url && reply.via === 'slack')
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
            keys: ['mod', 'enter'],
            together: true,
            last: !reactable,
            onpick: () => onsend(draft),
          },
        ]
      : []),
    // Often all a message needs (a review request you've done): ✅ on it, as you.
    ...(reactable
      ? [
          {
            label: 'React ✅',
            detail: `on ${sender ?? reply?.to}’s message, instead of a reply`,
            together: true,
            last: true,
            onpick: () => onreact('white_check_mark'),
          },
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
    // In quarantine: treat its sender as adversarial for good, or let it out.
    ...(note.danger && note.source?.from_id
      ? [
          {
            label: `Always treat ${note.source.from ?? 'them'} as adversarial`,
            detail: 'everything from them goes to quarantine, never read by Pico',
            onpick: onadversary,
          },
        ]
      : []),
    ...(note.danger ? [{ label: 'Not an attack', detail: 'back with your other cards', quiet: true, onpick: onsafe }] : []),
    { label: 'Ask or reply…', quiet: true, hint: 'type, then', keys: ['mod', 'enter'], onpick: onreply },
    ...(finished ? [] : [done]),
    ...(!note.danger && note.source ? [{ label: 'It’s an attack', quiet: true, onpick: ondanger }] : []),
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
    // Its own buttons and links do their thing; anywhere else opens or closes it, unless it
    // ends a text selection in it, open (you were copying).
    if ((e.target as Element).closest('button, a, input, textarea, label')) return
    if (selected && selecting(e.currentTarget)) return
    onselect()
  }}
>
  <div class="head">
    {#if note.danger}<span class="danger" role="img" aria-label="Looks like an attack" title="Looks like an attack: {note.danger}"
        ><ShieldAlert size={14} /></span
      >{:else if priority}<PriorityIcon icon={priority.icon} name={priority.name} />{/if}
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
    <DevId id="c{note.id}" />{#if note.task_id !== null}<DevId id="t{note.task_id}" />{/if}
    <span class="meta" title={note.task_id === null ? undefined : `t${note.task_id}`}>{ago(note.updated_at, now)}</span>
  </div>
  {#if note.danger}<p class="why-danger">Looks like an attack: {note.danger}</p>{/if}
  <!-- Where it came from, its project and the PRs and issues it's about: under the title, so the
       title has the whole line. -->
  {#if project || space || note.refs.length > 0 || involved.length > 0}
    <div class="pills">
      {#if project || space}<ProjectChip name={project} {space} />{/if}
      {#each shownPeople as name (name)}<PersonPill {name} {onopen} />{/each}
      {#if morePeople > 0}<span class="more-people" title={involved.slice(PEOPLE_SHOWN).join(', ')}>+{morePeople}</span>{/if}
      {#each note.refs as r (r.url ?? r.id)}<RefChip ref={r} {onopen} />{/each}
    </div>
  {/if}
  {#if selected && note.origin}
    <div class="origin">came up in “{note.origin}”</div>
  {/if}
  {#if selected && note.merged.length > 0}
    <div class="origin merged">
      also {note.merged.map((m) => `“${m.title}”`).join(', ')}, about the same thing
    </div>
  {/if}
  <!-- Where it came from leads the message: Slack's mark (it opens the message), who said it,
       then what they said. -->
  <!-- Who said it and where open in Slack: a DM with them, the conversation. -->
  {#snippet link(text: string, url: string | null, what: string, cls: string)}{#if url}<button
        type="button"
        class="slack-link {cls}"
        title={what}
        onclick={(e) => {
          e.stopPropagation()
          onopen(url)
        }}>{text}</button
      >{:else}<span class={cls}>{text}</span>{/if}{/snippet}
  {#snippet from()}{#if note.source}<SourceChip source={note.source} {onopen} inline />{#if sender}{@render link(
          sender,
          places.person,
          `Message ${sender} in Slack`,
          'sender',
        )}{/if}{/if}{/snippet}
  {#if reply && !selected}
    <!-- Closed: what it answers; a new message in a channel, what it says. -->
    <div class="body clamped">{@render from()}<Linked text={channelPost ? reply.draft : reply.said} {onopen} /></div>
  {:else if note.body && !reply}
    <div class="body" class:clamped={!selected}>{@render from()}<Linked text={note.body} {onopen} /></div>
  {:else if note.source && !reply}
    <div class="body">{@render from()}{@render link(note.source.place, places.place, `Open ${note.source.place} in Slack`, 'place')}</div>
  {/if}

  {#if selected && reply}
    <!-- What it answers (a new message in a channel answers nothing: the Send says where it goes). -->
    {#if !channelPost}
      <div class="said">
        <div class="who">
          {#if note.source}<SourceChip source={note.source} {onopen} inline />{/if}{@render link(
            reply.to,
            places.person,
            `Message ${reply.to} in Slack`,
            '',
          )} · {@render link(reply.place, places.place, `Open ${reply.place} in Slack`, '')}
        </div>
        <LongText text={reply.said}><Linked text={reply.said} {onopen} /></LongText>
      </div>
    {/if}
    {#if note.body}<div class="body"><Linked text={note.body} {onopen} /></div>{/if}
    {#if reply.failed}
      <p class="unsent" role="status"><TriangleAlert size={12} /> Didn’t go out: {reply.failed}</p>
    {/if}
    <label class="draft">
      <span class="who">Your reply</span>
      <textarea
        bind:this={box}
        bind:value={draft}
        rows="1"
        spellcheck="true"
        aria-label="Your reply to {reply.to}"
        oninput={() => {
          edited = true
          keepReply(note.id, draft)
          lookUp()
        }}
        onblur={() => (people = [])}
        onclick={(e) => e.stopPropagation()}
        onkeydown={(e) => {
          // Someone to @mention: choose and take them here.
          if (people.length > 0) {
            const n = people.length
            const plain = !e.metaKey && !e.ctrlKey && !e.altKey && !e.shiftKey
            if (e.key === 'ArrowDown' || e.key === 'ArrowUp') chosen = (chosen + (e.key === 'ArrowDown' ? 1 : n - 1)) % n
            else if ((e.key === 'Tab' || e.key === 'Enter') && plain) void takePerson(people[chosen]!)
            else if (e.key === 'Escape') people = []
            if (['ArrowDown', 'ArrowUp', 'Escape'].includes(e.key) || ((e.key === 'Tab' || e.key === 'Enter') && plain)) {
              e.preventDefault()
              e.stopPropagation()
              return
            }
          }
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
      {#if people.length > 0}
        <ul class="people" role="listbox" aria-label="People">
          {#each people as p, i (p.value)}
            <!-- svelte-ignore a11y_click_events_have_key_events -->
            <li
              role="option"
              aria-selected={i === chosen}
              class:active={i === chosen}
              onmousedown={(e) => {
                e.preventDefault()
                void takePerson(p)
              }}
            >
              {#if p.avatar}<img class="avatar" src={p.avatar} alt="" />{/if}
              <span class="label">{p.label}</span>
              {#if p.detail}<span class="detail">{p.detail}</span>{/if}
            </li>
          {/each}
        </ul>
      {/if}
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
            >{#if a.url && !a.text && !a.path && mention(a.url)?.kind === 'artifact'}<span class="claude-mark"
                ><Asterisk size={13} /></span
              >{:else if a.url && !a.text && !a.path}<ExternalLink size={13} />{:else}<FileText size={13} />{/if}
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
          {@const m = mention(url)}
          {#if m}
            <Mention {m} {url} {onopen} title={note.artifacts.find((a) => a.url === url)?.title} />
          {:else}
            <a
              href={url}
              title={url}
              onclick={(e) => {
                e.preventDefault()
                e.stopPropagation()
                onopen(url)
              }}>{shortLink(url)} <ExternalLink size={11} /></a
            >
          {/if}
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
  {#if selected}<FeedbackBox about="c{note.id}" />{/if}
</div>

<style>
  .more-people {
    align-self: center;
    color: var(--dim);
    font: 11px var(--sans);
  }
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
  .read-button .claude-mark {
    display: inline-flex;
  }
  .read-button .claude-mark :global(svg) {
    color: var(--claude);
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
  .draft {
    position: relative;
  }
  /* A send that didn't go out: why, over the box with what you wrote. */
  .unsent {
    display: flex;
    align-items: center;
    gap: 5px;
    margin: 8px 0 0;
    color: var(--red);
    font-size: 12px;
  }
  /* Who the @name could be: over what's below, like the prompt's suggestions. */
  .people {
    position: absolute;
    z-index: 5;
    top: 100%;
    left: 0;
    right: 0;
    max-width: 420px;
    margin: 2px 0 0;
    padding: 4px;
    list-style: none;
    border: 1px solid var(--border-strong);
    border-radius: 10px;
    background: var(--panel);
    box-shadow: 0 8px 24px rgb(0 0 0 / 0.18);
  }
  .people li {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 5px 8px;
    border-radius: 6px;
    font: 13px var(--sans);
  }
  .people li.active {
    background: var(--hover);
  }
  .people .avatar {
    width: 18px;
    height: 18px;
    border-radius: 50%;
    object-fit: cover;
  }
  .people .label {
    flex: none;
    color: var(--text);
  }
  .people .detail {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    color: var(--dim);
  }
  .said {
    padding: 6px 10px;
    border-left: 2px solid var(--border-strong);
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
    background: var(--tint);
    color: var(--text);
    font: 13px/1.45 var(--sans);
    resize: none;
    overflow: hidden;
    outline: none;
  }
  .draft textarea:focus {
    border-color: var(--dim);
  }
  /* A name or a place that opens in Slack: the text it was, underlined when pointed at. */
  .slack-link {
    padding: 0;
    border: 0;
    background: none;
    color: inherit;
    font: inherit;
    cursor: pointer;
  }
  .slack-link:hover {
    text-decoration: underline;
    text-underline-offset: 2px;
  }
  .danger {
    flex: none;
    display: inline-flex;
    color: var(--red);
  }
  .why-danger {
    margin: 2px 0 0;
    color: var(--red);
    font: 12px var(--sans);
  }
  .sender {
    margin-right: 6px;
    color: var(--text);
    font-weight: 500;
  }
  .place {
    color: var(--dim);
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
