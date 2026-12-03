<script lang="ts">
  import type { Fact } from '../api/types/Fact'

  let { facts }: { facts: Fact[] } = $props()
</script>

<!-- Label and value, with a dot that says good or bad news at a glance. -->
<dl class="facts">
  {#each facts as f, i (i)}
    <dt>{f.label}</dt>
    <dd>
      {#if f.tone}<span class="dot {f.tone}" aria-label={f.tone}></span>{/if}
      {f.value}
    </dd>
  {/each}
</dl>

<style>
  .facts {
    display: grid;
    grid-template-columns: max-content 1fr;
    gap: 2px 16px;
    margin: 0;
  }
  dt {
    color: var(--dim);
  }
  dd {
    margin: 0;
    display: flex;
    align-items: baseline;
    gap: 7px;
    color: var(--text);
    min-width: 0;
    overflow-wrap: anywhere;
  }
  .dot {
    flex: none;
    width: 7px;
    height: 7px;
    border-radius: 50%;
    transform: translateY(-1px);
    background: var(--dim);
  }
  .dot.ok {
    background: var(--green);
  }
  .dot.warn {
    background: var(--yellow);
  }
  .dot.bad {
    background: var(--red);
  }
</style>
