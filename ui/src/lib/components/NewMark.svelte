<script lang="ts">
  // A card you haven't opened yet: a dot in your accent at its left edge, like Mail's. It sits in
  // the card's margin, so the title doesn't move when it goes.
</script>

<span class="new" role="img" aria-label="new" title="New: not opened yet"></span>

<style>
  .new {
    position: absolute;
    top: calc(8px + 0.75em - 3.5px);
    left: 3px;
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: var(--accent);
  }
</style>
