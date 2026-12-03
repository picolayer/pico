<script lang="ts">
  import { PLAIN_ACK, type Monism } from '../monism.svelte'

  let { monism }: { monism: Monism } = $props()

  const time = (iso: string) => new Date(iso).toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' })
</script>

<!-- Like Claude Code: `❯` is you, `●` is the lead, `✻` while it thinks. Oldest first. -->
{#if monism.exchanges.length > 0}
  <ol class="feed" aria-label="Conversation">
    {#each monism.exchanges as x (x.id)}
      <li class="exchange">
        {#if x.said || x.asked}
          <div class="you">
            <span class="mark" aria-hidden="true">❯</span>
            <span class="text">{x.said?.text ?? x.asked}</span>
            {#if x.said?.state === 'sending'}<span class="meta">sending…</span>{/if}
          </div>
          {#if x.said?.state === 'failed'}
            <div class="note error">{x.said.error}</div>
          {:else if x.said?.ack && x.said.ack !== PLAIN_ACK}
            <div class="note">{x.said.ack}</div>
          {/if}
          {#if x.said && monism.thinking(x.said)}
            <div class="thinking"><span aria-hidden="true">✻</span> Thinking…</div>
          {/if}
        {/if}
        {#each x.replies as r (r.id)}
          <div class="reply">
            <span class="mark" aria-hidden="true">●</span>
            <span class="text">{r.message.text}</span>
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
    padding: 4px 0 0;
    display: grid;
    gap: 10px;
  }
  .exchange {
    display: grid;
    gap: 6px;
  }
  .you,
  .reply {
    display: flex;
    align-items: baseline;
    gap: 1ch;
    padding: 0 16px;
  }
  /* Your line stands out the way Claude Code's prompt history does: a band, not a dimmer color. */
  .you {
    padding-top: 3px;
    padding-bottom: 3px;
    background: var(--raised);
  }
  .text {
    flex: 1;
    min-width: 0;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }
  .you .mark {
    color: var(--muted);
  }
  .reply .mark {
    color: var(--text);
  }
  .meta,
  time {
    flex: none;
    color: var(--dim);
    font: 12px var(--sans);
  }
  .note,
  .thinking {
    padding: 0 16px 0 calc(16px + 2ch);
    color: var(--muted);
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
