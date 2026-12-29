<!--
  EmptyState — fills a view that has nothing to show, says why, and offers the
  next step. Leave the title out for small cases such as a filter with no match.
-->
<script lang="ts">
  import type { Snippet } from "svelte";

  let { title, children, action }: { title?: string; children: Snippet; action?: Snippet } = $props();
</script>

<div class="empty">
  {#if title}<h2>{title}</h2>{/if}
  <p>{@render children()}</p>
  {@render action?.()}
</div>

<style>
  .empty {
    display: grid;
    justify-items: center;
    gap: var(--space-2);
    padding: 64px var(--space-4);
    text-align: center;
  }

  h2 {
    margin: 0;
    font-family: var(--font-title);
    font-size: var(--fs-heading);
    font-weight: 680;
    line-height: var(--lh-title);
  }

  p {
    max-width: 44ch;
    margin: 0 0 var(--space-2);
    color: var(--text-2);
    text-wrap: balance;
  }
</style>
