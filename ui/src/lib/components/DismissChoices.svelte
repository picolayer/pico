<script lang="ts" module>
  /** When "later" can be, from `now`: in an hour, in three, tomorrow at 9, next Monday at 9 (like
   * Slack's reminders). */
  export function laterTimes(now: Date): { label: string; at: Date }[] {
    const at9 = (days: number) => {
      const d = new Date(now)
      d.setDate(d.getDate() + days)
      d.setHours(9, 0, 0, 0)
      return d
    }
    // Next Monday: a week on when it's Monday today.
    const toMonday = (8 - now.getDay()) % 7 || 7
    return [
      { label: 'In 1 hour', at: new Date(now.getTime() + 60 * 60_000) },
      { label: 'In 3 hours', at: new Date(now.getTime() + 3 * 60 * 60_000) },
      { label: 'Tomorrow at 9:00', at: at9(1) },
      { label: 'Monday at 9:00', at: at9(toMonday) },
    ]
  }
</script>

<script lang="ts">
  import { AlarmClock, MessageSquareX, X } from '@lucide/svelte'
  import { tick } from 'svelte'

  // "Later, or not needed": have it come back later, or put it away as not needed, saying why if
  // you like (monism learns from it). Done is on the card itself.
  let {
    ondismiss,
    onlater,
    onclose,
  }: {
    ondismiss: (why?: string) => void
    onlater: (at: Date) => void
    onclose: () => void
  } = $props()

  const times = laterTimes(new Date())
  let saying = $state(false)
  let why = $state('')
  let field: HTMLInputElement | undefined = $state()

  async function say() {
    saying = true
    await tick()
    field?.focus()
  }
</script>

<!-- Escape anywhere in it keeps the card. -->
<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
<div
  class="dismiss"
  role="group"
  aria-label="Later, or not needed"
  tabindex="-1"
  onkeydown={(e) => {
    if (e.key === 'Escape') {
      e.preventDefault()
      e.stopPropagation()
      onclose()
    } else if (e.target instanceof HTMLInputElement) {
      // What you type here (Return too) is for this, not the panel's keys.
      e.stopPropagation()
    }
  }}
>
  {#if saying}
    <form
      class="why"
      onsubmit={(e) => {
        e.preventDefault()
        if (why.trim()) ondismiss(why.trim())
      }}
    >
      <input
        bind:this={field}
        bind:value={why}
        aria-label="Why it's not needed"
        placeholder="Why? (not mine, already done, …) monism learns from it"
        autocomplete="off"
      />
      <button type="submit" class="pill strong" disabled={!why.trim()}>Put away</button>
    </form>
  {:else}
    <div class="row">
      <span class="label"><AlarmClock size={13} /> Remind me</span>
      {#each times as t (t.label)}
        <button type="button" class="pill" title={t.at.toLocaleString()} onclick={() => onlater(t.at)}>{t.label}</button>
      {/each}
      <span class="label"><MessageSquareX size={13} /> Not needed</span>
      <button type="button" class="pill" onclick={() => ondismiss()}>Put away</button>
      <button type="button" class="pill" onclick={() => void say()}>Say why…</button>
    </div>
  {/if}
  <button type="button" class="close" aria-label="Keep it" title="Keep it (Esc)" onclick={onclose}><X size={13} /></button>
</div>

<style>
  .dismiss {
    display: flex;
    align-items: flex-start;
    gap: 6px;
    margin: 2px 0 0 26px;
    outline: none;
  }
  .row {
    flex: 1;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px;
  }
  .why {
    flex: 1;
    display: flex;
    gap: 6px;
  }
  .label {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    margin-left: 6px;
    color: var(--dim);
    font-size: 12px;
  }
  .pill {
    box-sizing: border-box;
    display: inline-flex;
    align-items: center;
    gap: 5px;
    height: var(--pill-h);
    padding: 0 10px;
    border: 1px solid var(--border-strong);
    border-radius: 999px;
    background: none;
    color: var(--text);
    font: 12px var(--sans);
    white-space: nowrap;
  }
  .pill:hover:not(:disabled) {
    background: var(--hover);
  }
  .pill.strong {
    font-weight: 500;
  }
  .pill:disabled {
    opacity: 0.5;
  }
  input {
    flex: 1;
    min-width: 0;
    height: var(--pill-h);
    box-sizing: border-box;
    padding: 0 10px;
    border: 1px solid var(--border-strong);
    border-radius: 999px;
    background: var(--raised);
    color: var(--text);
    font: 12px var(--sans);
    outline: none;
  }
  .close {
    flex: none;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: var(--pill-h);
    height: var(--pill-h);
    padding: 0;
    border: 0;
    border-radius: 999px;
    background: none;
    color: var(--dim);
  }
  .close:hover {
    background: var(--hover);
    color: var(--text);
  }
</style>
