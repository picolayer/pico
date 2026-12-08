<script lang="ts">
  import { onMount } from 'svelte'
  import { describe, type Api } from '../api/client'
  import type { AgentUsage } from '../api/types/AgentUsage'
  import type { PlanWindow } from '../api/types/PlanWindow'
  import type { Spent } from '../api/types/Spent'
  import { ago, until } from '../format'
  import Group from './ui/Group.svelte'
  import Row from './ui/Row.svelte'

  // Settings → Usage: each agent account's plan (its 5-hour and weekly windows, as the agent last
  // reported them) and what Pico used of it. Looked at again while it's open.
  let { api }: { api: Api } = $props()

  let agents = $state<AgentUsage[] | null>(null)
  let error = $state<string | null>(null)
  let now = $state(Date.now())

  async function load() {
    try {
      agents = (await api.agentsUsage()).agents
      error = null
    } catch (e) {
      error = `Can't reach pico: ${describe(e)}`
    }
    now = Date.now()
  }

  onMount(() => {
    void load()
    const t = setInterval(() => void load(), 30_000)
    return () => clearInterval(t)
  })

  /** "3:10 PM" today, "Mon 9:00 AM" this week, "Dec 12" later. */
  function resets(iso: string): string {
    const at = new Date(iso)
    const time = at.toLocaleTimeString([], { hour: 'numeric', minute: '2-digit' })
    if (at.toDateString() === new Date(now).toDateString()) return time
    if (at.getTime() - now < 6 * 86_400_000) return `${at.toLocaleDateString([], { weekday: 'short' })} ${time}`
    return at.toLocaleDateString([], { month: 'short', day: 'numeric' })
  }

  /** 1234 → "1.2k", 3400000 → "3.4M". */
  function count(n: number): string {
    if (n < 1000) return String(n)
    if (n < 1_000_000) return `${(n / 1000).toFixed(1)}k`
    return `${(n / 1_000_000).toFixed(1)}M`
  }

  function spent(s: Spent): string {
    if (s.steps === 0) return 'nothing'
    // Most of a long turn is read back from the prompt cache: say so, or the count misleads.
    const cached = s.tokens > 0 && s.cached_tokens > 0 ? ` (${Math.round((s.cached_tokens / s.tokens) * 100)}% cached)` : ''
    return `$${s.cost_usd.toFixed(2)} · ${count(s.tokens)} tokens${cached} · ${s.steps} ${s.steps === 1 ? 'step' : 'steps'}`
  }

  /** How full: calm, getting there, nearly out. */
  function level(used: number): string {
    return used >= 0.9 ? 'high' : used >= 0.7 ? 'mid' : 'low'
  }

  /** The windows the agent reported, named. */
  function windows(a: AgentUsage): [string, PlanWindow][] {
    const all: [string, PlanWindow | null][] = [
      ['5-hour', a.five_hour],
      ['Weekly', a.seven_day],
      ['Weekly, past the plan', a.seven_day_overage],
    ]
    return all.flatMap(([label, w]) => (w ? [[label, w] as [string, PlanWindow]] : []))
  }
</script>

<p class="lede">
  Each agent's plan, as the agent last said, and what Pico used of it: the lead's steps and the workers' turns. Costs
  are at API prices; a plan covers them.
</p>
{#if agents}
  {#if agents.length === 0}<p class="lede">No agents yet.</p>{/if}
  {#each agents as a (a.name)}
    <Group title={a.name}>
      {#snippet aside()}
        <span class="aside">
          {#if a.account}<span class="account" title="Who this folder is signed in to Claude as now">as {a.account}</span>{/if}
          {#if a.limit}
            <span class="out" role="status">Out of usage{#if a.limit.resets_at}&nbsp;until {resets(a.limit.resets_at)}{/if}</span>
          {:else if a.seen_at}
            <span class="seen" title={new Date(a.seen_at).toLocaleString()}>as of {ago(a.seen_at, now)}</span>
          {/if}
        </span>
      {/snippet}
      {#each windows(a) as [label, w] (label)}
        {@const pct = Math.round(w.used * 100)}
        <Row {label}>
          <span class="window">
            <span
              class="bar {level(w.used)}"
              role="meter"
              aria-label="{a.name}: {label}"
              aria-valuemin={0}
              aria-valuemax={100}
              aria-valuenow={pct}
              aria-valuetext={pct >= 100 && w.resets_at ? `all used, back in ${until(w.resets_at, now)}` : `${pct}% used`}><span style:width="{Math.min(100, pct)}%"></span></span
            >
            <!-- All used: how long until it's back, not "100%". -->
            <span class="pct" class:back={pct >= 100 && w.resets_at}
              >{pct >= 100 && w.resets_at ? until(w.resets_at, now) : `${pct}%`}</span
            >
            <span class="resets">{w.resets_at ? `resets ${resets(w.resets_at)}` : ''}</span>
          </span>
        </Row>
      {:else}
        <Row
          detail={a.kind === 'claude'
            ? 'Its plan shows once it has worked: Claude Code says how much is used with each answer.'
            : "Its plan isn't read yet."}
        />
      {/each}
      <Row label="24 hours"><span class="spent">{spent(a.day)}</span></Row>
      <Row label="7 days"><span class="spent">{spent(a.week)}</span></Row>
    </Group>
  {/each}
{/if}
{#if error}<p class="error" role="alert">{error}</p>{/if}

<style>
  .lede {
    margin: 0 2px 14px;
    color: var(--muted);
    line-height: 1.45;
  }
  .aside {
    display: inline-flex;
    align-items: baseline;
    gap: 10px;
  }
  .account {
    color: var(--dim);
  }
  .seen {
    color: var(--dim);
  }
  .out {
    color: var(--red);
  }
  .window {
    display: grid;
    grid-template-columns: minmax(80px, 180px) minmax(3em, auto) 9.5em;
    align-items: center;
    gap: 10px;
    font-size: 12px;
  }
  .bar {
    height: 6px;
    overflow: hidden;
    border-radius: 999px;
    background: var(--border-strong);
  }
  .bar > span {
    display: block;
    height: 100%;
    border-radius: inherit;
    background: var(--accent);
  }
  .bar.mid > span {
    background: var(--yellow);
  }
  .bar.high > span {
    background: var(--red);
  }
  .pct {
    text-align: right;
    font: 12px var(--mono);
  }
  .pct.back {
    color: var(--red);
  }
  .resets {
    overflow: hidden;
    color: var(--dim);
    white-space: nowrap;
    text-overflow: ellipsis;
  }
  .spent {
    color: var(--muted);
    font-size: 12.5px;
  }
  .error {
    margin: 10px 2px 0;
    color: var(--red);
  }
</style>
