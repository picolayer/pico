<script lang="ts" module>
  import { CircleCheck, CircleHelp, CircleMinus, CirclePause, CircleX, LoaderCircle } from '@lucide/svelte'
  import type { TaskStatus } from '../api/types/TaskStatus'

  /** A task's status in words. */
  export const STATUS: Record<TaskStatus, string> = {
    starting: 'starting',
    running: 'working',
    awaiting_decision: 'waiting on you',
    blocked: 'blocked',
    idle: 'paused',
    queued: 'waiting for usage',
    done: 'done',
    failed: 'failed',
    stopped: 'stopped',
  }

  /** A task's status as an icon. */
  export const statusIcon = (s: TaskStatus) =>
    s === 'done'
      ? CircleCheck
      : s === 'failed' || s === 'blocked'
        ? CircleX
        : s === 'awaiting_decision'
          ? CircleHelp
          : s === 'stopped'
            ? CircleMinus
            : s === 'idle' || s === 'queued'
              ? CirclePause
              : LoaderCircle
</script>

<script lang="ts">
  import { Popover } from 'bits-ui'
  import { focusPrompt, onCloseMenus } from '../menus'
  import type { TaskLine } from '../api/types/TaskLine'
  import { ago } from '../format'

  // A task named in text: a pill with what it's called and how it went; open it for its summary
  // and the thread it's part of.
  let { task, thread = [] }: { task: TaskLine; thread?: TaskLine[] } = $props()

  const Icon = $derived(statusIcon(task.status))
  const when = $derived.by(() => {
    const a = ago(task.last_activity_at, Date.now())
    return a === 'now' ? 'just now' : `${a} ago`
  })
  let showing = $state(false)
  $effect(() => onCloseMenus(() => (showing = false)))
</script>

<Popover.Root bind:open={showing}>
  <Popover.Trigger class="task-chip {task.status}" aria-label="{task.title}, {STATUS[task.status]}" title="{task.title} ({STATUS[task.status]})"
    ><Icon size={11} /><span class="name">{task.title}</span></Popover.Trigger
  >
  <Popover.Content class="task-pop" sideOffset={6} align="start" aria-label="Task" onCloseAutoFocus={focusPrompt}>
    <div class="pop-title">{task.title}</div>
    <div class="pop-status {task.status}"><Icon size={12} /> {STATUS[task.status]} · {when}</div>
    {#if task.summary}<p class="pop-summary">{task.summary}</p>{/if}
    {#if task.blocker}<p class="pop-summary">{task.blocker}</p>{/if}
    {#if thread.length > 1}
      <div class="pop-label">Thread</div>
      <ol class="pop-thread">
        {#each thread as t (t.task_id)}
          {@const I = statusIcon(t.status)}
          <li class:here={t.task_id === task.task_id} class={t.status}><I size={11} /> {t.title}</li>
        {/each}
      </ol>
    {/if}
  </Popover.Content>
</Popover.Root>

<style>
  :global(.task-chip) {
    box-sizing: border-box;
    display: inline-flex;
    align-items: center;
    gap: 4px;
    max-width: 18em;
    height: var(--chip-h);
    padding: 0 8px;
    border: 1px solid var(--border-strong);
    border-radius: 999px;
    background: none;
    color: var(--text);
    font: 500 11px/1 var(--sans);
    vertical-align: 1px;
    cursor: pointer;
  }
  :global(.task-chip:hover) {
    background: var(--hover);
  }
  :global(.task-chip .name) {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  :global(.task-chip.done svg),
  :global(.task-pop .done svg) {
    color: var(--green);
  }
  :global(.task-chip.failed svg),
  :global(.task-chip.blocked svg),
  :global(.task-pop .failed svg),
  :global(.task-pop .blocked svg) {
    color: var(--red);
  }
  :global(.task-pop) {
    z-index: 60;
    width: min(320px, calc(100vw - 32px));
    padding: 10px 12px;
    border: 1px solid var(--border-strong);
    border-radius: 10px;
    background: var(--panel);
    box-shadow: 0 8px 24px rgb(0 0 0 / 0.2);
    color: var(--text);
    font: 13px/1.45 var(--sans);
  }
  :global(.task-pop .pop-title) {
    font-weight: 600;
  }
  :global(.task-pop .pop-status) {
    display: flex;
    align-items: center;
    gap: 5px;
    margin-top: 2px;
    color: var(--dim);
    font-size: 12px;
  }
  :global(.task-pop .pop-summary) {
    margin: 6px 0 0;
    color: var(--muted);
  }
  :global(.task-pop .pop-label) {
    margin-top: 8px;
    color: var(--dim);
    font-size: 11px;
  }
  :global(.task-pop .pop-thread) {
    margin: 2px 0 0;
    padding: 0;
    list-style: none;
  }
  :global(.task-pop .pop-thread li) {
    display: flex;
    align-items: center;
    gap: 5px;
    color: var(--muted);
    font-size: 12px;
  }
  :global(.task-pop .pop-thread li.here) {
    color: var(--text);
    font-weight: 500;
  }
</style>
