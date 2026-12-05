<script lang="ts" module>
  /** When something comes back, said the short way: "at 14:30", "tomorrow at 9:00", "Mon at 9:00". */
  export function whenBack(iso: string, now: Date): string {
    const at = new Date(iso)
    const time = at.toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' })
    const day = (d: Date) => new Date(d.getFullYear(), d.getMonth(), d.getDate()).getTime()
    const days = Math.round((day(at) - day(now)) / 86_400_000)
    if (days <= 0) return `at ${time}`
    if (days === 1) return `tomorrow at ${time}`
    if (days < 7) return `${at.toLocaleDateString([], { weekday: 'short' })} at ${time}`
    return `${at.toLocaleDateString([], { month: 'short', day: 'numeric' })} at ${time}`
  }
</script>

<script lang="ts">
  import { AlarmClock, BellRing, CalendarClock, X } from '@lucide/svelte'
  import type { LaterItem } from '../api/types/LaterItem'
  import DevId from './DevId.svelte'

  // What comes back later: cards you put off (back at their time, or now if you like), work
  // scheduled for a time or for a message, and reminders for your notes (both of which you can call
  // off).
  let { items, now, oncancel }: { items: LaterItem[]; now: number; oncancel: (key: string) => void } = $props()

  const scheduled = (i: LaterItem) => i.key.startsWith('s')
  const reminder = (i: LaterItem) => i.key.startsWith('n')
</script>

<section class="later" aria-label="Later">
  <div class="head"><span class="label">Later</span> <span class="count">{items.length}</span></div>
  <ul>
    {#each items as item (item.key)}
      <li>
        <span class="icon" aria-hidden="true"
          >{#if scheduled(item)}<CalendarClock size={13} />{:else if reminder(item)}<BellRing size={13} />{:else}<AlarmClock
              size={13}
            />{/if}</span
        >
        <span class="title">{item.title}</span>
        <DevId id={item.key} />
        <span class="when"
          >{item.waiting_for ? `when ${item.waiting_for} arrives` : item.at ? whenBack(item.at, new Date(now)) : ''}</span
        >
        {#if scheduled(item) || reminder(item)}
          <button
            type="button"
            class="act"
            aria-label="{reminder(item) ? 'No reminder for' : 'Call off'} “{item.title}”"
            title={reminder(item) ? 'No reminder' : 'Call it off'}
            onclick={() => oncancel(item.key)}
            ><X size={12} /></button
          >
        {:else}
          <button type="button" class="act text" onclick={() => oncancel(item.key)} aria-label="Bring back “{item.title}” now"
            >Bring back</button
          >
        {/if}
      </li>
    {/each}
  </ul>
</section>

<style>
  .later {
    margin: 10px 0 0;
  }
  .head {
    display: flex;
    align-items: center;
    gap: 6px;
    margin: 0 12px 2px;
    font: 500 11px var(--sans);
    color: var(--dim);
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0 8px;
  }
  li {
    display: flex;
    align-items: center;
    gap: 8px;
    min-width: 0;
    padding: 4px 6px;
    border-radius: 6px;
    font: 13px var(--sans);
  }
  li:hover {
    background: var(--hover);
  }
  .icon {
    flex: none;
    display: inline-flex;
    color: var(--dim);
  }
  .title {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .when {
    flex: none;
    color: var(--dim);
    font-size: 12px;
    max-width: 45%;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .act {
    flex: none;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    height: 20px;
    min-width: 20px;
    padding: 0;
    border: 0;
    border-radius: 999px;
    background: none;
    color: var(--dim);
    font: 12px var(--sans);
  }
  .act.text {
    padding: 0 8px;
  }
  .act:hover {
    background: var(--hover);
    color: var(--text);
  }
</style>
