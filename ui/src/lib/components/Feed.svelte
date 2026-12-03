<script lang="ts">
  import type { Monism } from '../monism.svelte'

  let { monism }: { monism: Monism } = $props()
</script>

{#if monism.feed.length > 0}
  <ol class="feed" aria-label="Conversation">
    {#each monism.feed as item (item.id)}
      {#if item.kind === 'said'}
        <li class="said">
          <div><span class="mark" aria-hidden="true">❯</span> {item.text}</div>
          <div class="sub">
            <span aria-hidden="true">⎿</span>
            {#if item.state === 'sending'}
              <span class="dim">sending…</span>
            {:else if item.state === 'failed'}
              <span class="error">{item.error}</span>
            {:else}
              <span class="dim">{item.ack}</span>
              {#if monism.thinking(item)}<span class="thinking"><span aria-hidden="true">✻</span> thinking…</span>{/if}
            {/if}
          </div>
        </li>
      {:else}
        <li class="lead"><span class="mark" aria-hidden="true">●</span> {item.message.text}</li>
      {/if}
    {/each}
  </ol>
{/if}

<style>
  .feed {
    list-style: none;
    margin: 0;
    padding: 10px 16px 4px;
    display: grid;
    gap: 6px;
  }
  .said {
    color: var(--muted);
  }
  .sub {
    padding-left: 2ch;
    display: flex;
    gap: 1ch;
    color: var(--dim);
  }
  .mark {
    color: var(--dim);
  }
  .lead .mark {
    color: var(--text);
  }
  .lead {
    white-space: pre-wrap;
  }
  .error {
    color: var(--red);
  }
  .thinking {
    color: var(--accent);
    animation: pulse 1.6s ease-in-out infinite;
  }
  @keyframes pulse {
    50% {
      opacity: 0.45;
    }
  }
</style>
