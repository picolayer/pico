<script lang="ts">
  import { Paperclip } from '@lucide/svelte'
  import { type Exchange, type Pico, PLAIN_ACK } from '../pico.svelte'
  import TaskChips from './TaskChips.svelte'
  import Status from './Status.svelte'
  import VisualBlock from './VisualBlock.svelte'
  import Markdown from './Markdown.svelte'

  let { x, pico }: { x: Exchange; pico: Pico } = $props()

  const signal = $derived(x.said?.signalId ?? x.replies[0]?.message.signal_id ?? null)
  const tasks = $derived(pico.tasksFor(signal))
  const cards = $derived(pico.cardsFor(signal))

  const time = (iso: string) => new Date(iso).toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' })
</script>

<!-- `❯` is you, `●` is the lead. -->
{#if x.said || x.asked}
  <div class="you">
    <span class="mark" aria-hidden="true">❯</span>
    <span class="text"
      >{x.said?.text ?? x.asked}{#if x.said?.files?.length}<span class="files" title={x.said.files.join(', ')}
          ><Paperclip size={11} />{x.said.files.join(', ')}</span
        >{/if}</span
    >
    {#if x.said?.state === 'sending'}<span class="meta">sending…</span>{/if}
  </div>
  {#if x.said?.state === 'failed'}
    <div class="note error">{x.said.error}</div>
  {:else if x.said?.ack && x.said.ack !== PLAIN_ACK}
    <div class="note">{x.said.ack}</div>
  {/if}
  {#if x.said && pico.thinking(x.said)}
    {@const st = pico.stateOf(x.said)}
    <div class="note">
      {#if st.phase === 'working'}<Status kind={st.kind} detail={st.detail} />{:else}<Status kind="thinking" />{/if}
    </div>
  {/if}
{/if}
{#each x.replies as r (r.id)}
  <div class="reply">
    <span class="mark" aria-hidden="true">●</span>
    <span class="text"
      ><Markdown
        text={r.message.text}
        compact
        onopen={(url) => {
          pico.track('opened_link', { from: 'chat' })
          pico.host.openUrl(url)
        }}
      /></span
    >
    <time datetime={r.message.created_at}>{time(r.message.created_at)}</time>
  </div>
  {#if r.message.visual}
    <div class="visual"><VisualBlock visual={r.message.visual} /></div>
  {/if}
{/each}
{#if tasks.length > 0 || cards.length > 0}
  <TaskChips
    {tasks}
    {cards}
    onopen={() => (pico.layout === 'threads' ? pico.showThreads('working', 'mouse') : pico.showView('tasks', 'mouse'))}
    onopencard={(c) => {
      pico.showView('cards', 'mouse')
      pico.selectNote(c.id)
    }}
  />
{/if}

<style>
  .files {
    display: inline-flex;
    align-items: center;
    gap: 3px;
    margin-left: 6px;
    color: var(--dim);
    font-size: 12px;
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
  .visual {
    padding: 0 16px 0 calc(16px + 2ch);
    color: var(--muted);
  }
  .error {
    color: var(--red);
  }
</style>
