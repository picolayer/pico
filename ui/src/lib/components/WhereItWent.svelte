<script lang="ts">
  import { describe, type Api } from '../api/client'
  import type { Spend } from '../api/types/Spend'
  import type { SpendItem } from '../api/types/SpendItem'
  import type { SpendReport } from '../api/types/SpendReport'
  import Group from './ui/Group.svelte'
  import Row from './ui/Row.svelte'
  import Segmented from './ui/Segmented.svelte'

  // Settings → Usage → Where it went: tokens, money, the agents' time and yours, per project, PR or
  // issue, task and card, to judge later what was worth it; and how much a System-1 model (a fast
  // classifier) could have done instead.
  let { api }: { api: Api } = $props()

  type By = 'projects' | 'refs' | 'tasks' | 'cards'
  const PERIODS = [
    { value: '1', label: '24 hours' },
    { value: '7', label: '7 days' },
    { value: '30', label: '30 days' },
  ] as const
  const BY = [
    { value: 'projects', label: 'Projects' },
    { value: 'refs', label: 'PRs & issues' },
    { value: 'tasks', label: 'Tasks' },
    { value: 'cards', label: 'Cards' },
  ] as const

  let days = $state<'1' | '7' | '30'>('7')
  let by = $state<By>('projects')
  let report = $state<SpendReport | null>(null)
  let error = $state<string | null>(null)

  async function load(d: string) {
    try {
      report = await api.spend(Number(d))
      error = null
    } catch (e) {
      error = `Can't reach pico: ${describe(e)}`
    }
  }

  $effect(() => {
    const d = days
    void load(d)
    const t = setInterval(() => void load(d), 60_000)
    return () => clearInterval(t)
  })

  /** 1234 → "1.2k", 3400000 → "3.4M". */
  function count(n: number): string {
    if (n < 1000) return String(n)
    if (n < 1_000_000) return `${(n / 1000).toFixed(1)}k`
    return `${(n / 1_000_000).toFixed(1)}M`
  }

  /** "1h 05m", "4m", "12s". */
  function time(ms: number): string {
    const s = Math.floor(ms / 1000)
    if (s < 60) return `${s}s`
    if (s < 3600) return `${Math.floor(s / 60)}m`
    return `${Math.floor(s / 3600)}h ${String(Math.floor((s % 3600) / 60)).padStart(2, '0')}m`
  }

  function cost(s: Spend): string {
    return `$${s.cost_usd.toFixed(2)} · ${count(s.tokens)} tokens`
  }

  /** Whose time it took: the agents', yours, and how long it waited on you. */
  function times(s: Spend): string {
    const parts = [`agents ${time(s.agent_ms)}`, `you ${time(s.user_ms)}`]
    if (s.waited_ms > 0) parts.push(`waited on you ${time(s.waited_ms)}`)
    return parts.join(' · ')
  }

  function share(s: Spend): number {
    return s.tokens === 0 ? 0 : Math.round((s.system1_tokens / s.tokens) * 100)
  }

  const items = $derived<SpendItem[]>(report ? report[by] : [])

  /** A source's steps, and how big each was on average: big steps are a big context. */
  function each(s: Spend): string {
    return s.steps === 0 ? times(s) : `${s.steps} ${s.steps === 1 ? 'step' : 'steps'}, ${count(Math.round(s.tokens / s.steps))} tokens each · ${times(s)}`
  }
</script>

<Group title="Where it went" hint="Projects and tasks add up to the whole; a card or a PR counts all the work behind it, so they overlap. Your time is reading cards and writing to Pico, on this Mac and the iPhone.">
  {#snippet aside()}
    <Segmented label="Over the last" options={PERIODS} value={days} onchange={(d) => (days = d)} />
  {/snippet}
  {#if report}
    <Row label="All of it" detail={times(report.total)}>
      <span class="spent">{cost(report.total)} · {report.total.steps} {report.total.steps === 1 ? 'step' : 'steps'}</span>
    </Row>
    <Row
      label="A System-1 model could do"
      detail="Steps that only picked or sorted: nothing to do, put away, merged, recommended, moved. A fast classifier could take them."
    >
      <span class="spent" data-testid="system1">
        {share(report.total)}% · ${report.total.system1_cost_usd.toFixed(2)} · {count(report.total.system1_tokens)} tokens
      </span>
    </Row>
  {/if}
</Group>

<Group title="By">
  {#snippet aside()}
    <Segmented label="Where it went, by" options={BY} value={by} onchange={(b) => (by = b)} />
  {/snippet}
  {#each items as i (i.kind + i.id)}
    <Row label={i.title || i.id} detail="{i.kind === 'project' ? '' : `${i.id} · `}{times(i.spend)}{i.why?.signs.length ? `\n${i.why.signs.join(' · ')}` : ''}">
      <span class="spent">
        {cost(i.spend)}{#if i.spend.system1_tokens > 0}<span class="s1" title="What a System-1 model could have done"
            >{` · ${share(i.spend)}% System-1`}</span
          >{/if}
      </span>
    </Row>
  {:else}
    <Row detail={report ? 'Nothing yet in this time.' : 'Looking…'} />
  {/each}
</Group>
{#if by === 'projects' && report && report.unowned.length > 0}
  <Group
    title="With no project"
    hint="Work that ran in a whole code folder rather than one project, by folder; and steps that started no work, by what started them. With how many steps, and how big: a big step is a big context."
  >
    {#each report.unowned as i (i.id)}
      <Row label={i.title} detail={each(i.spend)}>
        <span class="spent">
          {cost(i.spend)}{#if i.spend.system1_tokens > 0}<span class="s1">{` · ${share(i.spend)}% System-1`}</span>{/if}
        </span>
      </Row>
    {/each}
  </Group>
{/if}
{#if error}<p class="error" role="alert">{error}</p>{/if}

<style>
  .spent {
    color: var(--muted);
    font-size: 12.5px;
    white-space: nowrap;
  }
  .s1 {
    color: var(--dim);
  }
  .error {
    margin: 10px 2px 0;
    color: var(--red);
  }
</style>
