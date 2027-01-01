<!--
  StickyProblem — a problem shown below the thing it's about. There it doesn't
  push down what's being used, and it stays in view while that scrolls.
-->
<script lang="ts">
  import { Callout } from "#lib/ui/index.ts";

  /** Null when there's nothing wrong. */
  let { problem }: { problem: string | null } = $props();
</script>

{#if problem}<div><Callout alert>{problem}</Callout></div>{/if}

<style>
  div {
    position: sticky;
    bottom: 0;
    /* The callout is see-through, so what it covers would show behind it. */
    background: var(--bg-side);
  }
</style>
