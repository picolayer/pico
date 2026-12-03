<script lang="ts">
  import type { Monism } from '../monism.svelte'

  let { monism }: { monism: Monism } = $props()

  const time = (iso: string) => new Date(iso).toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' })
</script>

{#if monism.exchanges.length > 0}
  <ol class="feed" aria-label="Conversation">
    {#each monism.exchanges as x (x.id)}
      <li class="exchange">
        {#if x.said}
          <div class="said"><span class="mark" aria-hidden="true">❯</span> {x.said.text}</div>
          <div class="sub">
            <span aria-hidden="true">⎿</span>
            {#if x.said.state === 'sending'}
              <span class="dim">sending…</span>
            {:else if x.said.state === 'failed'}
              <span class="error">{x.said.error}</span>
            {:else}
              <span class="dim">{x.said.ack}</span>
              {#if monism.thinking(x.said)}<span class="thinking"><span aria-hidden="true">✻</span> thinking…</span>{/if}
            {/if}
          </div>
        {:else if x.asked}
          <div class="said"><span class="mark" aria-hidden="true">❯</span> {x.asked}</div>
        {/if}
        {#each x.replies as r (r.id)}
          <div class="reply">
            <span class="text"><span class="mark" aria-hidden="true">●</span> {r.message.text}</span>
            <time datetime={r.message.created_at}>{time(r.message.created_at)}</time>
          </div>
        {/each}
      </li>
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
  .exchange {
    display: grid;
    gap: 2px;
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
  .reply .mark {
    color: var(--text);
  }
  .reply {
    display: flex;
    align-items: baseline;
    gap: 12px;
  }
  .reply .text {
    flex: 1;
    min-width: 0;
    white-space: pre-wrap;
  }
  time {
    flex: none;
    color: var(--dim);
    font: 12px var(--sans);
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
