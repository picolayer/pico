<script lang="ts">
  import { Box, ChartNoAxesColumnIncreasing, Check, ChevronRight, CircleDot, Inbox, ListFilter, Search, SlidersHorizontal, UserRound, Users, X } from '@lucide/svelte'
  import { tick } from 'svelte'
  import { DropdownMenu, Popover } from 'bits-ui'
  import { MOD } from '../format'
  import { focusPrompt, onCloseMenus } from '../menus'
  import { GROUP_BYS, KINDS, ORDERS, type FilterField, type GroupBy, type Order } from '../inbox'
  import { LEVEL_NAMES } from '../priorities'
  import { projectColor, projectIcon } from '../looks.svelte'
  import type { Pico } from '../pico.svelte'
  import PriorityIcon from './PriorityIcon.svelte'
  import Select from './ui/Select.svelte'
  import Switch from './ui/Switch.svelte'

  // Over the inbox: what's filtered (each field a chip, × drops it), then unread only, the filter
  // menu and how the cards show. Like Linear's inbox.
  let { pico }: { pico: Pico } = $props()

  type Choice = { value: string | number; label: string; icon?: 'priority' | 'project' }
  type Field = { field: FilterField; label: string; icon: typeof Box; choices: Choice[] }

  const facts = $derived(pico.allItems.map((i) => pico.facts(i)))
  const distinct = (xs: (string | null)[]) => [...new Set(xs.map((x) => x ?? ''))].sort((a, b) => (a === '' ? 1 : b === '' ? -1 : a.localeCompare(b)))
  /** Each field, with the values the inbox's cards have (and any picked that none has now). */
  const fields = $derived<Field[]>([
    {
      field: 'kind',
      label: 'Type',
      icon: CircleDot,
      choices: KINDS.filter((k) => facts.some((f) => f.kind === k.value) || pico.filters.kind.includes(k.value)),
    },
    {
      field: 'from',
      label: 'From',
      icon: UserRound,
      choices: distinct([...facts.map((f) => f.from), ...pico.filters.from]).map((v) => ({ value: v, label: v || 'Pico' })),
    },
    {
      // Not only who sent it: who else is in the group DM, who it mentions.
      field: 'involved',
      label: 'Involved',
      icon: Users,
      choices: distinct([...facts.flatMap((f) => f.people), ...pico.filters.involved]).map((v) => ({ value: v, label: v })),
    },
    {
      field: 'project',
      label: 'Project',
      icon: Box,
      choices: distinct([...facts.map((f) => f.project), ...pico.filters.project]).map((v) => ({ value: v, label: v || 'No project', icon: 'project' as const })),
    },
    {
      field: 'priority',
      label: 'Priority',
      icon: ChartNoAxesColumnIncreasing,
      choices: LEVEL_NAMES[pico.priorities.count].map((name, i) => ({ value: i, label: name, icon: 'priority' as const })),
    },
  ])
  const picked = (f: FilterField, v: string | number) => (pico.filters[f] as (string | number)[]).includes(v)
  /** The chips: each field with anything picked, and what. */
  const active = $derived(
    fields
      .filter((f) => pico.filters[f.field].length > 0)
      .map((f) => ({
        ...f,
        said: f.choices
          .filter((c) => picked(f.field, c.value))
          .map((c) => c.label)
          .join(', '),
      })),
  )

  let query = $state('')
  let filtering = $state(false)
  let displaying = $state(false)
  // Gone with the island, or when Pico loses focus.
  $effect(() =>
    onCloseMenus(() => {
      filtering = false
      displaying = false
    }),
  )

  // ⌘F (or the magnifier): the find field, with the cursor in it.
  let field: HTMLInputElement | undefined = $state()
  $effect(() => {
    if (pico.findFocus === 0) return
    void tick().then(() => {
      field?.focus()
      field?.select()
    })
  })

  function findKey(e: KeyboardEvent) {
    if (e.key === 'Escape') {
      e.preventDefault()
      pico.stopFinding('key')
      // Back to the prompt, where typing goes.
      document.querySelector<HTMLElement>('[aria-label="Message to Pico"]')?.focus()
    } else if (e.key === 'ArrowDown' || e.key === 'Enter') {
      // To the first card found; the keys work on the cards from there.
      e.preventDefault()
      pico.selectFirst('key')
      document.querySelector<HTMLElement>('[aria-label="Message to Pico"]')?.focus()
    } else if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === 'f') {
      e.preventDefault()
      field?.select()
    }
  }
  const found = $derived(
    query.trim() === ''
      ? []
      : fields.flatMap((f) =>
          f.choices.filter((c) => `${f.label} ${c.label}`.toLowerCase().includes(query.trim().toLowerCase())).map((c) => ({ f, c })),
        ),
  )
</script>

{#snippet choiceIcon(f: Field, c: Choice)}
  {#if c.icon === 'priority'}
    <PriorityIcon icon={pico.priorities.icons[c.value as number] ?? 'none'} />
  {:else if c.icon === 'project' && c.value !== ''}
    {@const Icon = projectIcon(c.value as string) ?? Box}
    <span class="project-icon" style:color={projectColor(c.value as string)}><Icon size={14} /></span>
  {/if}
{/snippet}

{#if pico.finding}
  <div class="find">
    <Search size={14} />
    <input
      bind:this={field}
      class="inbox-find"
      placeholder="Find in inbox…"
      aria-label="Find in inbox"
      bind:value={pico.query}
      onkeydown={findKey}
    />
    <button type="button" aria-label="Stop finding" title="Stop finding (Esc)" onclick={() => pico.stopFinding('mouse')}><X size={14} /></button>
  </div>
{/if}

<div class="inbox-bar">
  <div class="chips">
    {#each active as a (a.field)}
      <span class="filter-chip" title="{a.label}: {a.said}">
        <a.icon size={11} /><span class="what">{a.label}: {a.said}</span>
        <button type="button" aria-label="Stop filtering by {a.label.toLowerCase()}" onclick={() => pico.clearFilters('mouse', a.field)}
          ><X size={11} /></button
        >
      </span>
    {/each}
    {#if pico.display.unreadOnly || active.length > 0 || pico.query.trim()}
      <span class="hidden">{pico.hidden === 0 ? 'none hidden' : `${pico.hidden} hidden`}</span>
    {/if}
  </div>

  <button
    type="button"
    class="tool"
    class:on={pico.finding}
    aria-label="Find in inbox"
    title="Find in inbox ({MOD}F)"
    onclick={() => (pico.finding ? pico.stopFinding('mouse') : pico.find('mouse'))}><Search size={15} /></button
  >

  <button
    type="button"
    class="tool"
    class:on={pico.display.unreadOnly}
    aria-pressed={pico.display.unreadOnly}
    aria-label="Show unread only"
    title={pico.display.unreadOnly ? 'Show everything' : 'Show unread only'}
    onclick={() => pico.setDisplay({ unreadOnly: !pico.display.unreadOnly }, 'mouse')}
    ><span class="unread-icon"><Inbox size={15} /><span class="dot"></span></span></button
  >

  <DropdownMenu.Root bind:open={filtering} onOpenChange={(open) => !open && (query = '')}>
    <DropdownMenu.Trigger class="tool{active.length ? ' on' : ''}" aria-label="Filter" title="Filter"><ListFilter size={15} /></DropdownMenu.Trigger>
    <DropdownMenu.Portal>
      <DropdownMenu.Content class="menu inbox-menu" align="end" sideOffset={6} onCloseAutoFocus={focusPrompt}>
        <input
          class="menu-search"
          placeholder="Add filter…"
          aria-label="Find a filter"
          bind:value={query}
          onkeydown={(e) => {
            // Typing goes into the field, not to the menu's type-to-find.
            if (e.key.length === 1 || e.key === 'Backspace') e.stopPropagation()
          }}
        />
        <DropdownMenu.Separator class="menu-sep" />
        {#if query.trim() !== ''}
          {#each found as { f, c } (`${f.field}:${c.value}`)}
            <DropdownMenu.CheckboxItem
              class="menu-item"
              closeOnSelect={false}
              checked={picked(f.field, c.value)}
              onCheckedChange={() => pico.toggleFilter(f.field, c.value, 'mouse')}
            >
              <span class="box" class:on={picked(f.field, c.value)} aria-hidden="true"><Check size={11} strokeWidth={3} /></span>
              {@render choiceIcon(f, c)}<span class="menu-text">{c.label}<span class="menu-detail">{f.label}</span></span>
            </DropdownMenu.CheckboxItem>
          {:else}
            <div class="menu-label">No filter matches.</div>
          {/each}
        {:else}
          {#each fields as f (f.field)}
            <DropdownMenu.Sub>
              <DropdownMenu.SubTrigger class="menu-item" disabled={f.choices.length === 0}>
                <f.icon size={14} />{f.label}<span class="menu-hint"><ChevronRight size={12} /></span>
              </DropdownMenu.SubTrigger>
              <DropdownMenu.SubContent class="menu inbox-menu" sideOffset={4}>
                {#each f.choices as c (c.value)}
                  <DropdownMenu.CheckboxItem
                    class="menu-item"
                    closeOnSelect={false}
                    checked={picked(f.field, c.value)}
                    onCheckedChange={() => pico.toggleFilter(f.field, c.value, 'mouse')}
                  >
                    <span class="box" class:on={picked(f.field, c.value)} aria-hidden="true"><Check size={11} strokeWidth={3} /></span>
                    {@render choiceIcon(f, c)}{c.label}
                  </DropdownMenu.CheckboxItem>
                {/each}
              </DropdownMenu.SubContent>
            </DropdownMenu.Sub>
          {/each}
          {#if active.length > 0}
            <DropdownMenu.Separator class="menu-sep" />
            <DropdownMenu.Item class="menu-item" onSelect={() => pico.clearFilters('mouse')}><X size={14} />Clear filters</DropdownMenu.Item>
          {/if}
        {/if}
      </DropdownMenu.Content>
    </DropdownMenu.Portal>
  </DropdownMenu.Root>

  <Popover.Root bind:open={displaying}>
    <Popover.Trigger class="tool" aria-label="Display options" title="Display options"><SlidersHorizontal size={15} /></Popover.Trigger>
    <Popover.Content
      class="menu inbox-display"
      align="end"
      sideOffset={6}
      aria-label="Display options"
      onOpenAutoFocus={(e) => {
        // Not into the first pop-up button, where a focus ring would show: the box itself takes
        // the keys (Esc, Tab).
        e.preventDefault()
        ;(e.currentTarget as HTMLElement | null)?.focus()
      }}
      onCloseAutoFocus={focusPrompt}
    >
      <div class="option">
        <span>Group by</span>
        <Select label="Group by" options={GROUP_BYS} value={pico.display.groupBy} onchange={(v: GroupBy) => pico.setDisplay({ groupBy: v }, 'mouse')} />
      </div>
      <div class="option">
        <span>Ordering</span>
        <Select label="Ordering" options={ORDERS} value={pico.display.order} onchange={(v: Order) => pico.setDisplay({ order: v }, 'mouse')} />
      </div>
      <div class="menu-sep"></div>
      <div class="option">
        <span>Show unread first</span>
        <Switch label="Show unread first" checked={pico.display.unreadFirst} onchange={(on) => pico.setDisplay({ unreadFirst: on }, 'mouse')} />
      </div>
      <div class="option">
        <span>Show what's put off</span>
        <Switch label="Show what's put off" checked={pico.display.showLater} onchange={(on) => pico.setDisplay({ showLater: on }, 'mouse')} />
        <Switch
          label="Open the next card after acting"
          checked={pico.display.openNext}
          onchange={(on) => pico.setDisplay({ openNext: on }, 'mouse')}
        />
      </div>
    </Popover.Content>
  </Popover.Root>
</div>

<style>
  .inbox-bar {
    display: flex;
    align-items: center;
    gap: 2px;
    min-height: 28px;
    margin: 0 10px 2px;
  }
  .chips {
    flex: 1;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 4px;
    min-width: 0;
  }
  .filter-chip {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    max-width: 100%;
    height: var(--chip-h);
    padding: 0 2px 0 7px;
    border: 1px solid var(--border);
    border-radius: 999px;
    color: var(--muted);
    font: 11px var(--sans);
  }
  .filter-chip .what {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .filter-chip button {
    display: inline-flex;
    padding: 2px;
    border: 0;
    border-radius: 999px;
    background: none;
    color: var(--dim);
  }
  .filter-chip button:hover {
    background: var(--hover);
    color: var(--text);
  }
  .hidden {
    color: var(--dim);
    font: 11px var(--sans);
  }
  .inbox-bar :global(.tool) {
    display: inline-flex;
    padding: 6px;
    border: 0;
    border-radius: 8px;
    background: none;
    color: var(--dim);
  }
  .inbox-bar :global(.tool:hover),
  .inbox-bar :global(.tool[data-state='open']) {
    background: var(--hover);
    color: var(--text);
  }
  .inbox-bar :global(.tool.on) {
    color: var(--text);
  }
  .unread-icon {
    position: relative;
    display: inline-flex;
  }
  .dot {
    position: absolute;
    top: -2px;
    right: -2px;
    width: 6px;
    height: 6px;
    border: 1.5px solid var(--panel);
    border-radius: 50%;
    background: var(--accent);
  }
  :global(.inbox-menu) {
    min-width: 200px;
  }
  /* A checklist: each pick a box, ticked in the accent; any number at once. */
  .box {
    flex: none;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    box-sizing: border-box;
    width: 14px;
    height: 14px;
    border: 1px solid var(--border-strong);
    border-radius: 4px;
    color: transparent;
  }
  .box.on {
    border-color: var(--accent);
    background: var(--accent);
    color: var(--accent-text);
  }
  .project-icon {
    display: inline-flex;
  }
  :global(.menu-search) {
    box-sizing: border-box;
    width: 100%;
    padding: 6px 9px;
    border: 0;
    background: none;
    color: var(--text);
    font: 13px var(--sans);
    outline: none;
  }
  :global(.menu-search::placeholder) {
    color: var(--dim);
  }
  :global(.inbox-display) {
    display: grid;
    gap: 2px;
    min-width: 260px;
    padding: 8px 10px;
  }
  .option {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
    min-height: 32px;
    color: var(--muted);
  }
  .find {
    display: flex;
    align-items: center;
    gap: 8px;
    margin: 0 10px 6px;
    padding: 0 6px 0 11px;
    height: 34px;
    border: 1px solid var(--accent);
    border-radius: 8px;
    background: var(--raised);
    color: var(--dim);
  }
  .find input {
    flex: 1;
    min-width: 0;
    border: 0;
    background: none;
    color: var(--text);
    font: 13px var(--sans);
    outline: none;
  }
  .find input::placeholder {
    color: var(--dim);
  }
  .find button {
    display: inline-flex;
    padding: 4px;
    border: 0;
    border-radius: 6px;
    background: none;
    color: var(--dim);
  }
  .find button:hover {
    background: var(--hover);
    color: var(--text);
  }
</style>
