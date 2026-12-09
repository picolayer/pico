<script lang="ts">
  import type { Person } from '../api/types/Person'
  import type { PersonAccess } from '../api/types/PersonAccess'
  import type { Pico } from '../pico.svelte'
  import Avatar from './Avatar.svelte'

  // All Pico knows about someone (in the reader): who they are in Slack and GitHub, and what it
  // learned about working with them. Edit changes it; what you don't know yet, Pico learns as it
  // goes, or from what you tell it.
  let { pico, person, onopen }: { pico: Pico; person: Person; onopen: (url: string) => void } = $props()

  const slack = $derived(pico.slackPersonUrl(person.slack_id))

  type Field = { key: keyof Person; label: string; list?: boolean }
  /** What Pico learns, in the order it matters for working with them. */
  const FIELDS: Field[] = [
    { key: 'title', label: 'Position' },
    { key: 'goal', label: 'Their goal' },
    { key: 'current_goal', label: 'What they’re after now' },
    { key: 'focus', label: 'What they work on', list: true },
    { key: 'expertise', label: 'What they know', list: true },
    { key: 'prefers', label: 'How they like things', list: true },
    { key: 'style', label: 'How you write to them' },
    { key: 'delegate', label: 'What you can hand them', list: true },
    { key: 'delegates_to_you', label: 'What they hand you', list: true },
  ]
  const has = (f: Field) => (f.list ? ((person[f.key] as string[] | undefined) ?? []).length > 0 : !!person[f.key])
  const known = $derived(FIELDS.filter(has))
  const unknown = $derived(FIELDS.filter((f) => !has(f)))

  let editing = $state(false)
  let draft = $state<Record<string, string>>({})
  function edit() {
    draft = { github: person.github ?? '', access: (person.access ?? []).map((a) => `${a.system}: ${a.level}`).join('\n') }
    for (const f of FIELDS) draft[f.key] = f.list ? ((person[f.key] as string[] | undefined) ?? []).join('\n') : ((person[f.key] as string | undefined) ?? '')
    editing = true
  }
  const lines = (s: string) =>
    s
      .split('\n')
      .map((l) => l.trim())
      .filter(Boolean)
  async function save() {
    const next: Person = { ...person, github: draft.github?.trim() || undefined }
    for (const f of FIELDS) (next as Record<string, unknown>)[f.key] = f.list ? lines(draft[f.key] ?? '') : draft[f.key]?.trim() || undefined
    next.access = lines(draft.access ?? '').flatMap((l): PersonAccess[] => {
      const at = l.indexOf(':')
      return at > 0 ? [{ system: l.slice(0, at).trim(), level: l.slice(at + 1).trim() }] : []
    })
    if (await pico.setPerson(next, 'mouse')) editing = false
  }
</script>

<div class="person-page">
  <div class="who">
    <Avatar name={person.name} src={person.avatar} size={44} />
    <div class="lines">
      {#if person.title}<span class="title">{person.title}</span>{/if}
      <span class="handles">
        {#if person.slack_handle}
          {#if slack}<button type="button" class="link" onclick={() => onopen(slack)}>Slack @{person.slack_handle}</button>{:else}<span
              >Slack @{person.slack_handle}</span
            >{/if}
        {/if}
        {#if person.github}<button type="button" class="link" onclick={() => onopen(`https://github.com/${person.github}`)}
            >GitHub {person.github}</button
          >{/if}
      </span>
    </div>
    {#if !editing}<button type="button" class="reader-button edit" onclick={edit}>Edit</button>{/if}
  </div>

  {#if editing}
    <form
      class="form"
      onsubmit={(e) => {
        e.preventDefault()
        void save()
      }}
    >
      <label>GitHub<input bind:value={draft.github} placeholder="login" spellcheck="false" /></label>
      {#each FIELDS as f (f.key)}
        <label
          >{f.label}{#if f.list}<span class="hint"> · one per line</span>{/if}
          {#if f.list}<textarea rows="2" bind:value={draft[f.key]}></textarea>{:else}<input bind:value={draft[f.key]} />{/if}
        </label>
      {/each}
      <label>What they may do<span class="hint"> · one per line, “AWS prod: read only”</span><textarea rows="2" bind:value={draft.access}></textarea></label>
      <span class="actions">
        <button type="submit" class="reader-button primary">Save</button>
        <button type="button" class="reader-button" onclick={() => (editing = false)}>Cancel</button>
      </span>
    </form>
  {:else}
    {#if known.length > 0 || (person.access ?? []).length > 0}
      <dl>
        {#each known.filter((f) => f.key !== 'title') as f (f.key)}
          <dt>{f.label}</dt>
          <dd>
            {#if f.list}
              <ul>
                {#each (person[f.key] as string[] | undefined) ?? [] as item (item)}<li>{item}</li>{/each}
              </ul>
            {:else}{person[f.key]}{/if}
          </dd>
        {/each}
        {#if (person.access ?? []).length > 0}
          <dt>What they may do</dt>
          <dd>
            <ul>
              {#each person.access ?? [] as a (a.system)}<li><span class="system">{a.system}</span> {a.level}</li>{/each}
            </ul>
          </dd>
        {/if}
      </dl>
    {/if}
    {#if unknown.length > 0}
      <p class="unknown">
        Not known yet: {unknown.map((f) => f.label.toLowerCase()).join(', ')}{(person.access ?? []).length ? '' : ', what they may do'}. Pico
        learns as it goes; tell it, or Edit.
      </p>
    {/if}
  {/if}
</div>

<style>
  .person-page {
    display: grid;
    gap: 16px;
  }
  .who {
    display: flex;
    align-items: center;
    gap: 12px;
  }
  .lines {
    flex: 1;
    display: grid;
    gap: 4px;
    min-width: 0;
  }
  .title {
    color: var(--text);
    font-size: 13px;
  }
  .handles {
    display: flex;
    flex-wrap: wrap;
    gap: 12px;
    color: var(--muted);
    font-size: 12px;
  }
  .link {
    padding: 0;
    border: 0;
    background: none;
    color: var(--blue);
    font: inherit;
  }
  .link:hover {
    text-decoration: underline;
  }
  dl {
    display: grid;
    grid-template-columns: minmax(120px, auto) 1fr;
    gap: 10px 16px;
    margin: 0;
    font-size: 13px;
  }
  dt {
    color: var(--dim);
  }
  dd {
    margin: 0;
    color: var(--text);
  }
  ul {
    margin: 0;
    padding-left: 16px;
  }
  .system {
    color: var(--muted);
  }
  .system::after {
    content: ':';
  }
  .unknown {
    margin: 0;
    color: var(--dim);
    font-size: 12px;
  }
  .form {
    display: grid;
    gap: 10px;
  }
  .form label {
    display: grid;
    gap: 4px;
    color: var(--muted);
    font-size: 12px;
  }
  .hint {
    color: var(--dim);
  }
  .form input,
  .form textarea {
    box-sizing: border-box;
    width: 100%;
    padding: 6px 8px;
    border: 1px solid var(--border-strong);
    border-radius: 7px;
    background: var(--panel);
    color: var(--text);
    font: 13px var(--sans);
    resize: vertical;
  }
  .actions {
    display: flex;
    gap: 8px;
  }
</style>
