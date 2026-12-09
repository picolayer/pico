<script lang="ts">
  import { Check, Copy } from '@lucide/svelte'

  // A phone number in what someone wrote: a click calls it (FaceTime, or your iPhone), the button
  // beside it copies it.
  let { text, url, onopen }: { text: string; url: string; onopen: (url: string) => void } = $props()
  let copied = $state(false)

  async function copy(e: MouseEvent) {
    e.preventDefault()
    e.stopPropagation()
    try {
      await navigator.clipboard.writeText(text)
      copied = true
      setTimeout(() => (copied = false), 1500)
    } catch {
      // Nothing to say: the number is right there to select.
    }
  }
</script>

<span class="phone"
  ><a
    class="call"
    href={url}
    title="Call {text}"
    onclick={(e) => {
      e.preventDefault()
      e.stopPropagation()
      onopen(url)
    }}>{text}</a
  ><button type="button" class="copy" aria-label={copied ? 'Copied' : `Copy ${text}`} title={copied ? 'Copied' : 'Copy'} onclick={copy}
    >{#if copied}<Check size={11} />{:else}<Copy size={11} />{/if}</button
  ></span
>

<style>
  .phone {
    display: inline-flex;
    align-items: baseline;
    gap: 3px;
    white-space: nowrap;
  }
  .call {
    color: var(--blue);
    text-decoration: none;
  }
  .call:hover {
    text-decoration: underline;
  }
  .copy {
    align-self: center;
    display: inline-flex;
    padding: 1px;
    border: 0;
    border-radius: 3px;
    background: none;
    color: var(--dim);
  }
  .copy:hover {
    background: var(--hover);
    color: var(--text);
  }
</style>
