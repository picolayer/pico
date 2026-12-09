<script lang="ts">
  import { ExternalLink } from '@lucide/svelte'
  import type { TaskLine } from '../api/types/TaskLine'
  import { ago, basename, isUrl } from '../format'
  import DevId from './DevId.svelte'

  let {
    task,
    now,
    onopen,
    onread,
  }: { task: TaskLine; now: number; onopen: (url: string) => void; onread?: () => void } = $props()
  // At work: how long it has been at it. Otherwise: when it last did something.
  const atWork = $derived(task.status === 'running' || task.status === 'starting')
  const when = $derived(
    atWork && task.started_at
      ? `for ${ago(task.started_at, now).replace('now', 'a moment')}`
      : ago(task.last_activity_at, now),
  )

  const tone = $derived(
    {
      starting: 'working',
      running: 'working',
      awaiting_decision: 'waiting',
      idle: 'idle',
      queued: 'waiting',
      done: task.unverified ? 'unverified' : 'done',
      blocked: 'blocked',
      failed: 'blocked',
      stopped: 'idle',
    }[task.status],
  )
  // A task waiting on you has its card above; repeating the question here is noise.
  const summary = $derived(
    (task.status === 'awaiting_decision' ? null : task.status === 'queued' ? task.line.replace(`${task.title}: `, '') : task.summary) ??
      {
        starting: 'starting',
        running: 'working',
        awaiting_decision: 'waiting on you',
        idle: 'paused',
        queued: 'waiting for usage',
        done: 'done',
        blocked: 'blocked',
        failed: 'failed',
        stopped: 'stopped',
      }[task.status],
  )
</script>

<!-- A click opens it in the reader: what it's doing, its steps so far, its thread. -->
<!-- svelte-ignore a11y_click_events_have_key_events -->
<!-- svelte-ignore a11y_no_static_element_interactions -->
<div
  class="task"
  class:opens={!!onread}
  data-testid="task"
  data-status={task.status}
  onclick={(e) => {
    if ((e.target as Element).closest('a, button')) return
    onread?.()
  }}
>
  <div class="head">
    <span class="dot {tone}" aria-hidden="true">●</span>
    <span class="title">{task.title}</span>
    <DevId id="t{task.task_id}" />
    <span class="meta" title={task.branch ?? undefined}>{[basename(task.repo), task.branch, when].filter(Boolean).join(' · ')}</span>
  </div>
  <div class="sub">
    <span aria-hidden="true">⎿</span>
    <span class="text">{summary}</span>
  </div>
  {#if task.proof}
    <div class="sub proof">
      <span aria-hidden="true">⎿</span>
      {#if isUrl(task.proof)}
        <a
          href={task.proof}
          onclick={(e) => {
            e.preventDefault()
            onopen(task.proof ?? '')
          }}>{task.proof.replace(/^https?:\/\//, '')} <ExternalLink size={11} /></a
        >
      {:else}
        <code>{task.proof}</code>
      {/if}
    </div>
  {:else if task.unverified}
    <div class="sub warn"><span aria-hidden="true">⎿</span> no proof given</div>
  {/if}
  {#if task.blocker}
    <div class="sub blocker"><span aria-hidden="true">⎿</span> {task.blocker}</div>
  {/if}
</div>

<style>
  .task {
    padding: 4px 16px;
  }
  .task.opens:hover {
    background: var(--hover);
    border-radius: 8px;
  }
  .head {
    display: flex;
    align-items: center;
    gap: 1ch;
    min-width: 0;
  }
  .title {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .meta {
    flex: 0 1 auto;
    min-width: 0;
    max-width: 55%;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    color: var(--dim);
    font: 12px var(--sans);
  }
  .sub {
    display: flex;
    gap: 1ch;
    padding-left: 2ch;
    color: var(--muted);
    min-width: 0;
  }
  .text {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .dot.working {
    color: var(--muted);
    animation: pulse 1.6s ease-in-out infinite;
  }
  .dot.waiting {
    color: var(--accent);
  }
  .dot.idle {
    color: var(--dim);
  }
  .dot.done {
    color: var(--green);
  }
  .dot.unverified,
  .warn {
    color: var(--yellow);
  }
  .dot.blocked,
  .blocker {
    color: var(--red);
  }
  .proof a {
    display: inline-flex;
    align-items: center;
    gap: 4px;
  }
  code {
    font: 12px var(--mono);
    color: var(--text);
  }
  @keyframes pulse {
    50% {
      opacity: 0.35;
    }
  }
</style>
