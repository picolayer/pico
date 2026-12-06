<script lang="ts">
  import type { Snippet } from 'svelte'
  import type { HTMLButtonAttributes } from 'svelte/elements'

  // The one button (docs/ui.md; its look is `.btn` in app.css, shared with bits-ui's buttons).
  let {
    variant = 'default',
    children,
    type = 'button',
    class: extra = '',
    ...rest
  }: HTMLButtonAttributes & { variant?: 'default' | 'primary' | 'quiet' | 'danger'; children: Snippet } = $props()
</script>

<button {type} class="btn {variant} {extra}" {...rest}>{@render children()}</button>
