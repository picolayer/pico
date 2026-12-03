<script lang="ts">
  import { Button } from 'bits-ui'

  let { desktop, onconnect }: { desktop: boolean; onconnect: (token: string) => void } = $props()
  let token = $state('')
</script>

<main class="connect">
  <h1><span aria-hidden="true">❯</span> monism isn't connected</h1>
  {#if desktop}
    <p>Start the daemon in a terminal, then reopen this window:</p>
    <pre>monism serve</pre>
  {:else}
    <p>Open this page from a terminal, which signs you in:</p>
    <pre>monism open</pre>
    <form
      onsubmit={(e) => {
        e.preventDefault()
        if (token.trim()) onconnect(token.trim())
      }}
    >
      <label for="token">or paste the token from <code>~/Library/Application Support/monism/token</code></label>
      <div class="row">
        <input id="token" type="password" bind:value={token} autocomplete="off" spellcheck="false" />
        <Button.Root type="submit" class="connect-button">connect</Button.Root>
      </div>
    </form>
  {/if}
</main>

<style>
  .connect {
    max-width: 640px;
    margin: 12vh auto 0;
    padding: 24px;
    background: var(--panel);
    border: 1px solid var(--border);
    border-radius: var(--radius);
  }
  h1 {
    margin: 0 0 12px;
    font: 600 15px var(--sans);
  }
  h1 span {
    color: var(--muted);
  }
  p,
  label {
    color: var(--muted);
  }
  pre {
    margin: 6px 0 16px;
    padding: 8px 12px;
    background: var(--bg);
    border-radius: 6px;
  }
  code {
    font: inherit;
    color: var(--text);
  }
  .row {
    display: flex;
    gap: 8px;
    margin-top: 6px;
  }
  input {
    flex: 1;
    padding: 6px 10px;
    background: var(--bg);
    border: 1px solid var(--border-strong);
    border-radius: 6px;
    color: var(--text);
    font: 13px var(--mono);
    outline: none;
  }
  input:focus {
    border-color: var(--cursor);
  }
  .row :global(.connect-button) {
    padding: 6px 14px;
    border-radius: 6px;
    border: 1px solid var(--border-strong);
    background: var(--raised);
    cursor: pointer;
  }
</style>
