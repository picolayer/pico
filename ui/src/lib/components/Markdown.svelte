<script lang="ts">
  import WebLink from './WebLink.svelte'
  import { type Inline, type List, blocks, withoutTitle } from '../markdown'
  import { mention } from '../mentions'
  import { taskParts, tasksHere } from '../taskref'
  import Mention from './Mention.svelte'
  import PhoneNumber from './PhoneNumber.svelte'
  import TaskChip from './TaskChip.svelte'

  // A write-up, as written: headings, lists, quotes, code, tables and links (which open in one
  // click). `compact`: a short answer in a chat or under a request, in the text around it.
  // `title`: what's shown above it already, so a first heading saying the same is left out.
  // `breaks`: plain text (a .txt file), whose line breaks are kept.
  let {
    text,
    onopen,
    compact = false,
    title,
    breaks = false,
  }: { text: string; onopen: (url: string) => void; compact?: boolean; title?: string; breaks?: boolean } =
    $props()

  const doc = $derived(withoutTitle(blocks(text, { breaks }), title))
  const tasks = tasksHere()

  /** A link written as its address (not with words of its own): shown as what it is. */
  function bare(p: { text: string; url: string }): boolean {
    return p.text === p.url || p.text === p.url.replace(/^https?:\/\/(www\.)?/, '')
  }
</script>

{#snippet plain(text: string)}{#each taskParts(text, tasks) as t, k (k)}{#if 'task' in t}<TaskChip
        task={t.task}
        thread={tasks?.thread(t.task) ?? []}
      />{:else}{t.text}{/if}{/each}{/snippet}

{#snippet line(parts: Inline[])}{#each parts as p, i (i)}{#if p.kind === 'bold'}<strong>{p.text}</strong
      >{:else if p.kind === 'italic'}<em>{p.text}</em>{:else if p.kind === 'code'}<code>{p.text}</code
      >{:else if p.kind === 'link' && p.url.startsWith('tel:')}<PhoneNumber text={p.text} url={p.url} {onopen} />{:else if p.kind === 'link' && mention(p.url)?.kind === 'artifact'}<Mention
        m={mention(p.url)!}
        url={p.url}
        title={p.text}
        {onopen}
      />{:else if p.kind === 'link' && mention(p.url) && (p.text === p.url || p.url.includes(p.text))}<Mention
        m={mention(p.url)!}
        url={p.url}
        {onopen}
      />{:else if p.kind === 'link' && bare(p)}<WebLink url={p.url} text={p.text} {onopen} />{:else if p.kind === 'link'}<a
        href={p.url}
        title={p.url}
        onclick={(e) => {
          e.preventDefault()
          onopen(p.url)
        }}>{p.text}</a
      >{:else}{@render plain(p.text)}{/if}{/each}{/snippet}

{#snippet items(b: List)}{#each b.items as item, k (k)}<li>
      {@render line(item.inline)}{#each item.lists as sub, s (s)}{@render listOf(sub)}{/each}
    </li>{/each}{/snippet}

{#snippet listOf(b: List)}{#if b.ordered}<ol>{@render items(b)}</ol>{:else}<ul>{@render items(b)}</ul>{/if}{/snippet}

<div class="md" class:compact class:breaks>
  {#each doc as b, i (i)}
    {#if b.kind === 'heading'}
      {#if b.level <= 1}<h2>{@render line(b.inline)}</h2>{:else if b.level === 2}<h3>{@render line(b.inline)}</h3>{:else}<h4
        >
          {@render line(b.inline)}
        </h4>{/if}
    {:else if b.kind === 'para'}
      <p>{@render line(b.inline)}</p>
    {:else if b.kind === 'list'}
      {@render listOf(b)}
    {:else if b.kind === 'quote'}
      <blockquote>{@render line(b.inline)}</blockquote>
    {:else if b.kind === 'code'}
      <pre><code>{b.text}</code></pre>
    {:else if b.kind === 'table'}
      <div class="table">
        <table class:printed={b.printed}>
          <thead>
            <tr>{#each b.head as cell, k (k)}<th style:text-align={b.align[k]}>{@render line(cell)}</th>{/each}</tr>
          </thead>
          <tbody>
            {#each b.rows as row, r (r)}
              <tr>{#each row as cell, k (k)}<td style:text-align={b.align[k]}>{@render line(cell)}</td>{/each}</tr>
            {/each}
          </tbody>
        </table>
      </div>
    {:else}
      <hr />
    {/if}
  {/each}
</div>

<style>
  .md {
    font: 13px/1.6 var(--sans);
    color: var(--text);
  }
  .md > :first-child {
    margin-top: 0;
  }
  .md > :last-child {
    margin-bottom: 0;
  }
  .md.compact {
    font: inherit;
  }
  .breaks p {
    white-space: pre-line;
  }
  .compact p,
  .compact ul,
  .compact ol,
  .compact pre,
  .compact blockquote,
  .compact .table {
    margin-bottom: 6px;
  }
  h2,
  h3,
  h4 {
    margin: 18px 0 6px;
    font-family: var(--sans);
    line-height: 1.3;
  }
  h2 {
    font-size: 16px;
    font-weight: 600;
  }
  h3 {
    font-size: 14px;
    font-weight: 600;
  }
  h4 {
    font-size: 13px;
    font-weight: 600;
    color: var(--muted);
  }
  p,
  ul,
  ol,
  blockquote,
  pre {
    margin: 0 0 10px;
  }
  ul,
  ol {
    padding-left: 20px;
  }
  li + li {
    margin-top: 3px;
  }
  /* A list under an item: tucked in, no gap after it. */
  li > ul,
  li > ol {
    margin: 3px 0 0;
  }
  blockquote {
    padding-left: 10px;
    border-left: 2px solid var(--border-strong);
    color: var(--muted);
  }
  code {
    padding: 1px 4px;
    border-radius: 4px;
    background: var(--hover);
  }
  pre {
    padding: 8px 10px;
    border-radius: 8px;
    background: var(--hover);
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }
  pre code {
    padding: 0;
    background: none;
  }
  /* Wide tables scroll sideways on their own; the page never does. */
  .table {
    margin: 0 0 10px;
    overflow-x: auto;
  }
  table {
    border-collapse: collapse;
    font-size: 12.5px;
    font-variant-numeric: tabular-nums;
  }
  /* A database's printout: values, one line each; the table scrolls sideways instead. */
  .printed td {
    white-space: nowrap;
  }
  th,
  td {
    padding: 5px 10px;
    border-bottom: 1px solid var(--border);
    text-align: left;
    vertical-align: top;
  }
  th {
    border-bottom-color: var(--border-strong);
    color: var(--muted);
    font-weight: 600;
    white-space: nowrap;
  }
  tr:last-child td {
    border-bottom: 0;
  }
  hr {
    border: 0;
    border-top: 1px solid var(--border);
    margin: 14px 0;
  }
</style>
