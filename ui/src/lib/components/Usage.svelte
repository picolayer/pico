<script lang="ts">
  import { onMount } from 'svelte'
  import { describe, type Api } from '../api/client'
  import type { AgentUsage } from '../api/types/AgentUsage'
  import type { PlanWindow } from '../api/types/PlanWindow'
  import type { Spent } from '../api/types/Spent'
  import { ago } from '../format'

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
  {#if agents.length === 0}<p class="hint">No agents yet.</p>{/if}
  <ul class="agents">
    {#each agents as a (a.name)}
      <li class="agent" aria-label={a.name}>
        <div class="head">
          <span class="who">
            <span class="name">{a.name}</span>
            {#if a.account}<span class="account" title="Who this folder is signed in to Claude as now">as {a.account}</span>{/if}
          </span>
          {#if a.limit}
            <span class="out" role="status"
              >Out of usage{#if a.limit.resets_at}&nbsp;until {resets(a.limit.resets_at)}{/if}</span
            >
          {:else if a.seen_at}
            <span class="seen" title={new Date(a.seen_at).toLocaleString()}>as of {ago(a.seen_at, now)}</span>
          {/if}
        </div>
        {#each windows(a) as [label, w] (label)}
          {@const pct = Math.round(w.used * 100)}
          <div class="window">
            <span class="label">{label}</span>
            <span
              class="bar {level(w.used)}"
              role="meter"
              aria-label="{a.name}: {label}"
              aria-valuemin={0}
              aria-valuemax={100}
              aria-valuenow={pct}
              aria-valuetext="{pct}% used"><span style:width="{Math.min(100, pct)}%"></span></span
            >
            <span class="pct">{pct}%</span>
            <span class="resets">{w.resets_at ? `resets ${resets(w.resets_at)}` : ''}</span>
          </div>
        {:else}
          <p class="hint">
            {a.kind === 'claude'
              ? 'Its plan shows once it has worked: Claude Code says how much is used with each answer.'
              : "Its plan isn't read yet."}
          </p>
        {/each}
        <dl class="spent">
          <dt>24 hours</dt>
          <dd>{spent(a.day)}</dd>
          <dt>7 days</dt>
          <dd>{spent(a.week)}</dd>
        </dl>
      </li>
    {/each}
  </ul>
{/if}
{#if error}<p class="error" role="alert">{error}</p>{/if}

<style>
  .lede,
  .hint {
    margin: 0 0 10px;
    color: var(--muted);
  }
  .agents {
    display: grid;
    gap: 10px;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .agent {
    display: grid;
    gap: 6px;
    padding: 10px 12px;
    border: 1px solid var(--border-strong);
    border-radius: 10px;
  }
  .agent .hint {
    margin: 0;
  }
  .head {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: 8px;
  }
  .who {
    display: inline-flex;
    align-items: baseline;
    gap: 8px;
    min-width: 0;
  }
  .name {
    font: 500 13px var(--mono);
  }
  .account {
    color: var(--dim);
    font-size: 12px;
  }
  .seen {
    color: var(--dim);
    font-size: 11px;
  }
  .out {
    color: var(--red);
    font-size: 12px;
  }
  .window {
    display: grid;
    grid-template-columns: 9.5em 1fr 3em 11em;
    align-items: center;
    gap: 10px;
    font-size: 12px;
  }
  .label {
    color: var(--muted);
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
  .resets {
    overflow: hidden;
    color: var(--dim);
    white-space: nowrap;
    text-overflow: ellipsis;
  }
  .spent {
    display: grid;
    grid-template-columns: 9.5em 1fr;
    gap: 2px 10px;
    margin: 4px 0 0;
    font-size: 12px;
  }
  .spent dt {
    color: var(--muted);
  }
  .spent dd {
    margin: 0;
    color: var(--text);
  }
  .error {
    margin: 10px 0 0;
    color: var(--red);
  }
</style>
