<!--
  Callout — a problem that stays on screen until it is dealt with. Use a Toast
  for news that can disappear by itself.
-->
<script lang="ts">
  import TriangleAlert from "@lucide/svelte/icons/triangle-alert";
  import type { Snippet } from "svelte";

  /** `alert` has screen readers interrupt to read it, so save it for new errors. */
  let { children, alert = false }: { children: Snippet; alert?: boolean } = $props();
</script>

<div class="callout" role={alert ? "alert" : undefined}>
  <TriangleAlert size={16} aria-hidden="true" />
  <div class="text">{@render children()}</div>
</div>

<style>
  .callout {
    display: flex;
    gap: var(--space-2);
    padding: 10px var(--space-3);
    border-radius: var(--radius-s);
    background: var(--danger-soft);
  }

  .callout :global(svg) {
    flex: none;
    color: var(--danger-text);
  }

  .text {
    min-width: 0;
    overflow-wrap: anywhere;
  }
</style>
