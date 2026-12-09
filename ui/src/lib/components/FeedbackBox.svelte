<script lang="ts">
  import { MessageSquarePlus } from '@lucide/svelte'
  import { getContext } from 'svelte'
  import { dev } from '../dev.svelte'
  import type { Pico } from '../pico.svelte'

  // In developer mode, on the open card: say something about it (what's off, what you'd want)
  // without putting it away. Kept with the card as it was, to go over later; what you said
  // before about it shows here.
  let { about }: { about: string } = $props()
  const pico = getContext<Pico | undefined>('pico')

  const said = $derived(pico?.feedbackOn(about) ?? [])
  let writing = $state(false)
  let text = $state('')

  async function save() {
    if (!pico || !text.trim()) return
    if (await pico.addFeedback(about, text.trim(), 'mouse')) {
      text = ''
      writing = false
    }
  }
</script>

{#if dev.on && pico}
  <div class="feedback">
    {#each said as f (f.id)}
      <p class="said" class:addressed={!!f.addressed_at} title={f.addressed_at ? `Dealt with${f.addressed ? `: ${f.addressed}` : ''}` : 'Not dealt with yet'}>
        {f.said}
      </p>
    {/each}
    {#if writing}
      <!-- svelte-ignore a11y_autofocus -->
      <textarea
        aria-label="Feedback on this card"
        placeholder="What's off about this card, or what you'd want instead. It stays up."
        rows="2"
        autofocus
        bind:value={text}
        onkeydown={(e) => {
          e.stopPropagation()
          if (e.key === 'Enter' && (e.metaKey || e.ctrlKey)) void save()
          if (e.key === 'Escape') writing = false
        }}
      ></textarea>
      <span class="actions">
        <button type="button" class="primary" disabled={!text.trim()} onclick={() => void save()}>Keep</button>
        <button type="button" onclick={() => (writing = false)}>Cancel</button>
      </span>
    {:else}
      <button type="button" class="add" onclick={() => (writing = true)}><MessageSquarePlus size={12} /> Feedback</button>
    {/if}
  </div>
{/if}

<style>
  .feedback {
    display: grid;
    gap: 6px;
    margin-top: 10px;
    padding-top: 8px;
    border-top: 1px dashed var(--border);
  }
  .said {
    margin: 0;
    padding-left: 8px;
    border-left: 2px solid var(--accent);
    color: var(--muted);
    font-size: 12px;
    white-space: pre-wrap;
  }
  .said.addressed {
    border-left-color: var(--border);
    color: var(--dim);
    text-decoration: line-through;
  }
  textarea {
    box-sizing: border-box;
    width: 100%;
    padding: 6px 8px;
    border: 1px solid var(--border-strong);
    border-radius: 7px;
    background: var(--panel);
    color: var(--text);
    font: 12px var(--sans);
    resize: vertical;
  }
  .actions {
    display: flex;
    gap: 6px;
  }
  button {
    padding: 2px 8px;
    border: 1px solid var(--border);
    border-radius: 6px;
    background: none;
    color: var(--muted);
    font: 12px var(--sans);
  }
  button.primary {
    border-color: var(--border-strong);
    color: var(--text);
  }
  button:disabled {
    opacity: 0.5;
  }
  .add {
    justify-self: start;
    display: inline-flex;
    align-items: center;
    gap: 4px;
    border-color: transparent;
    color: var(--dim);
  }
  .add:hover {
    color: var(--text);
  }
</style>
