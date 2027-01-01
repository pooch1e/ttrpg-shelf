<!--
  ControlRow — controls side by side, with the first one taking the spare
  width: a field and its button, or a menu and the tools for what's chosen.
-->
<script lang="ts">
  import type { Snippet } from "svelte";

  let { children }: { children: Snippet } = $props();
</script>

<div class="row">{@render children()}</div>

<style>
  .row {
    display: flex;
    align-items: center;
    gap: var(--space-1);
  }

  .row > :global(:first-child) {
    flex: 1;
  }
</style>
