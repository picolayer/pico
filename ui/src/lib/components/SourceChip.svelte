<script lang="ts">
  import type { CardSource } from '../api/types/CardSource'

  // Where a card came from outside monism: Slack's mark, small and in one colour, which opens
  // the message. It's an icon, not a pill: where a card came from isn't what it's about.
  let {
    source,
    onopen,
    inline = false,
  }: {
    source: CardSource
    onopen: (url: string) => void
    /** At the start of the message's line, in the text (not among the chips). */
    inline?: boolean
  } = $props()

  const what = $derived(`From Slack: ${[source.from, source.place].filter(Boolean).join(' in ')}`)
</script>

<button
  type="button"
  class="source"
  class:inline
  data-testid="source"
  title={source.url ? `${what} (opens it)` : what}
  aria-label={what}
  disabled={!source.url}
  onclick={(e) => {
    e.stopPropagation()
    if (source.url) onopen(source.url)
  }}
>
  <!-- Slack's mark in one colour, the text's: black on light, white on dark. -->
  <svg viewBox="0 0 24 24" width="14" height="14" aria-hidden="true" fill="currentColor">
    <path d="M5.04 15.17a2.53 2.53 0 1 1-2.52-2.53h2.52v2.53Zm1.27 0a2.53 2.53 0 0 1 5.05 0v6.31a2.53 2.53 0 1 1-5.05 0v-6.31Z" />
    <path d="M8.83 5.04a2.53 2.53 0 1 1 2.53-2.52v2.52H8.83Zm0 1.27a2.53 2.53 0 0 1 0 5.05H2.52a2.53 2.53 0 0 1 0-5.05h6.31Z" />
    <path d="M18.96 8.83a2.53 2.53 0 1 1 2.52 2.53h-2.52V8.83Zm-1.27 0a2.53 2.53 0 0 1-5.05 0V2.52a2.53 2.53 0 1 1 5.05 0v6.31Z" />
    <path d="M15.17 18.96a2.53 2.53 0 1 1-2.53 2.52v-2.52h2.53Zm0-1.27a2.53 2.53 0 0 1 0-5.05h6.31a2.53 2.53 0 0 1 0 5.05h-6.31Z" />
  </svg>
</button>

<style>
  .source {
    flex: none;
    align-self: center;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 22px;
    height: var(--chip-h);
    padding: 0;
    border: 0;
    border-radius: 6px;
    background: none;
    color: var(--text);
  }
  /* In a line of text: on the middle of its letters, a little room before the name. Not on a
     baseline: a button with no text has none of its own, and the app's WebKit puts it at the
     button's bottom, which lifted the mark above the words. 16px tall, so the line stays its
     height. */
  .source.inline {
    position: relative;
    top: -0.5px;
    width: 20px;
    height: 16px;
    margin: 0 4px 0 -3px;
    vertical-align: middle;
  }
  .source:hover:not(:disabled) {
    background: var(--hover);
  }
  .source:disabled {
    opacity: 0.7;
  }
</style>
