<script lang="ts">
  import { CircleX, Paperclip } from '@lucide/svelte'
  import type { FeedItem, Pico } from '../pico.svelte'
  import Linked from './Linked.svelte'
  import Markdown from './Markdown.svelte'
  import Status from './Status.svelte'
  import TaskChips from './TaskChips.svelte'
  import DevId from './DevId.svelte'

  let {
    r,
    pico,
    onopen,
  }: { r: Extract<FeedItem, { kind: 'said' }>; pico: Pico; onopen: (url: string) => void } = $props()

  const state = $derived(pico.stateOf(r))
  // While the tasks it started are at it (or need you), it stays, so nothing looks dropped.
  const tasks = $derived(state.phase === 'tasks' ? state.tasks : [])
  const busy = $derived(tasks.filter((t) => t.status === 'starting' || t.status === 'running'))
  const queued = $derived(tasks.some((t) => t.status === 'queued'))
  const waiting = $derived(tasks.some((t) => t.status === 'awaiting_decision'))
  const going = $derived(busy.length > 0 || queued || waiting)

  // Once it has ended, give it a moment to be seen, then let it go where it belongs.
  $effect(() => {
    const phase = state.phase
    if (phase === 'working' || phase === 'failed' || going) return
    const t = setTimeout(() => pico.settle(r.id), pico.settleAfter[phase])
    return () => clearTimeout(t)
  })
</script>

<div class="request {state.phase}" data-testid="request" data-phase={state.phase}>
  <div class="line">
    <span class="text"
      >{#if r.context}<span class="re">{`re: ${r.context} · `}</span>{/if}<Linked text={r.text} {onopen} />{#if r.files?.length}<span
          class="files"
          title={r.files.join(', ')}
          ><Paperclip size={11} />{r.files.length === 1 ? r.files[0] : `${r.files.length} files`}</span
        >{/if}</span
    >
    {#if r.signalId !== null}<DevId id="s{r.signalId}" />{/if}
    {#if state.phase === 'working'}
      <Status kind={state.kind} detail={state.detail} />
    {:else if busy.length > 0}
      <Status kind="working" detail={busy.length === 1 ? busy[0]!.summary : `${busy.length} tasks`} />
    {:else if waiting}
      <Status kind="waiting" />
    {:else if queued}
      <Status kind="queued" detail="out of usage; it starts when usage is back" />
    {:else if state.phase === 'failed'}
      <span class="error"><CircleX size={13} /> {state.error}</span>
    {/if}
  </div>
  {#if state.phase === 'tasks'}
    <TaskChips tasks={state.tasks} onopen={(t) => pico.read({ kind: 'task', taskId: t.task_id, title: t.title }, 'mouse')} />
  {:else if state.phase === 'card'}
    <TaskChips
      tasks={[]}
      cards={state.cards}
      onopen={() => {}}
      onopencard={(c) => {
        pico.showView('cards', 'mouse')
        pico.selectNote(c.id)
      }}
    />
  {:else if state.phase === 'reply'}
    <div class="reply"><Markdown text={state.text} {onopen} compact /></div>
  {/if}
</div>

<style>
  .request {
    display: grid;
    gap: 5px;
    padding: 6px 16px;
  }
  .line {
    display: flex;
    align-items: center;
    gap: 14px;
    min-width: 0;
  }
  .text {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    color: var(--muted);
  }
  .files {
    display: inline-flex;
    align-items: center;
    gap: 3px;
    margin-left: 6px;
    color: var(--dim);
    font-size: 12px;
  }
  .re {
    color: var(--dim);
  }
  .error {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    color: var(--red);
  }
  .reply {
    color: var(--text);
  }
  /* Chips sit flush with the request text here, not indented as in history. */
  .request :global(.chips) {
    padding: 0;
  }
</style>
