<script lang="ts">
  import { Switch } from 'bits-ui'

  // On or off (macOS's switch): the accent when on, like any pick.
  let {
    label,
    checked,
    onchange,
    disabled = false,
  }: { label: string; checked: boolean; onchange: (on: boolean) => void; disabled?: boolean } = $props()
</script>

<Switch.Root class="switch" aria-label={label} {checked} {disabled} onCheckedChange={onchange}>
  <Switch.Thumb class="thumb" />
</Switch.Root>

<style>
  :global(.switch) {
    display: inline-flex;
    flex: none;
    align-items: center;
    width: 34px;
    height: 20px;
    padding: 2px;
    border: 0;
    border-radius: 999px;
    background: var(--border-strong);
    transition: background 0.15s;
  }
  :global(.switch[data-state='checked']) {
    background: var(--accent);
  }
  :global(.switch:disabled) {
    opacity: 0.5;
  }
  :global(.switch:focus-visible) {
    outline: 2px solid var(--accent);
    outline-offset: 2px;
  }
  :global(.switch .thumb) {
    display: block;
    width: 16px;
    height: 16px;
    border-radius: 50%;
    background: #fff;
    box-shadow: 0 1px 2px rgb(0 0 0 / 0.35);
    transition: transform 0.15s;
  }
  :global(.switch[data-state='checked'] .thumb) {
    transform: translateX(14px);
  }
</style>
