<script lang="ts">
  import { LoaderCircle } from '@lucide/svelte'
  import { describe } from '../api/client'
  import type { Monism } from '../monism.svelte'
  import { providePreviews } from '../previews'
  import Markdown from './Markdown.svelte'

  // What a card's work made for you to read, in a window of its own (the reader's ⧉): to keep
  // open beside your work. The same text the reader shows, fetched the same way.
  let { monism, cardId, index }: { monism: Monism; cardId: number; index: number } = $props()

  providePreviews((url) => monism.preview(url))

  let doc = $state<{ title: string; text: string; path?: string | null } | null>(null)
  let error = $state<string | null>(null)

  $effect(() => {
    monism.artifact(cardId, index).then(
      (d) => {
        doc = d
        document.title = d.title
      },
      (e: unknown) => (error = describe(e)),
    )
  })

  /** Markdown, unless it's a file that clearly isn't. A .txt keeps its line breaks. */
  const prose = $derived(!doc?.path || /\.(md|markdown|txt)$/i.test(doc.path))
  const plainText = $derived(!!doc?.path && /\.txt$/i.test(doc.path))
</script>

<main class="read">
  {#if doc}
    <h1>{doc.title}</h1>
    {#if doc.path}<p class="path">{doc.path}</p>{/if}
    {#if prose}
      <Markdown text={doc.text} onopen={(url) => void monism.openLink(url)} title={doc.title} breaks={plainText} />
    {:else}
      <pre class="file">{doc.text}</pre>
    {/if}
  {:else if error}
    <p class="failed" role="alert">{error}</p>
  {:else}
    <p class="pending"><LoaderCircle size={12} /> opening…</p>
  {/if}
</main>

<style>
  .read {
    max-width: 760px;
    margin: 0 auto;
    padding: 28px 28px 48px;
    color: var(--text);
    font: 14px/1.6 var(--sans);
  }
  h1 {
    margin: 0 0 4px;
    font: 600 18px/1.3 var(--sans);
  }
  .path {
    margin: 0 0 18px;
    color: var(--dim);
    font: 12px var(--sans);
    word-break: break-all;
  }
  .file {
    color: var(--text);
    font: 12px/1.55 var(--mono);
    white-space: pre-wrap;
  }
  .failed {
    color: var(--red);
  }
  .pending {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    color: var(--dim);
  }
</style>
