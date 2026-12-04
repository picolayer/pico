<script lang="ts">
  import type { LinkPreview } from '../api/types/LinkPreview'
  import { previewsHere } from '../previews'

  // A link to a page, as a mention once we know what it is: its site's icon and name, and the
  // page's title (`✳ Claude Platform Docs Terraform provider`). Until then, or if there's nothing
  // to say, the link as it is.
  let { url, text, onopen }: { url: string; text: string; onopen: (url: string) => void } = $props()

  const previews = previewsHere()
  let p = $state<LinkPreview | null>(null)

  $effect(() => {
    p = null
    let gone = false
    void previews?.(url).then((found) => {
      if (!gone) p = found
    })
    return () => {
      gone = true
    }
  })

  function open(e: MouseEvent) {
    e.preventDefault()
    e.stopPropagation()
    onopen(url)
  }
</script>

{#if p}<a class="web" href={url} title={url} onclick={open}
    >{#if p.icon}<img class="icon" src={p.icon} alt="" />{/if}<span class="site">{p.site}</span
    >{#if p.title}{' '}<span class="title">{p.title}</span>{/if}</a
  >{:else}<a class="inline-link" href={url} title={url} onclick={open}>{text}</a>{/if}

<style>
  .web {
    color: inherit;
    text-decoration: none;
    overflow-wrap: anywhere;
  }
  .icon {
    width: 14px;
    height: 14px;
    margin-right: 5px;
    border-radius: 3px;
    object-fit: contain;
    vertical-align: -2px;
  }
  .site {
    color: var(--muted);
  }
  .title {
    color: var(--text);
    font-weight: 500;
    text-decoration: underline;
    text-decoration-color: var(--dim);
    text-underline-offset: 3px;
  }
  .web:hover .title {
    text-decoration-color: var(--text);
  }
  .web:hover .site {
    color: var(--text);
  }
  .inline-link {
    color: inherit;
    text-decoration: underline;
    text-decoration-color: var(--dim);
    text-underline-offset: 2px;
    overflow-wrap: anywhere;
  }
  .inline-link:hover {
    color: var(--text);
    text-decoration-color: var(--text);
  }
</style>
