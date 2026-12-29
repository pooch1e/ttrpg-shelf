<!--
  SectionHeading — titles a group inside a side panel, with room for one small
  action on the right.
-->
<script lang="ts">
  import type { Snippet } from "svelte";

  let { children, action }: { children: Snippet; action?: Snippet } = $props();
</script>

<div class="heading">
  <h3>{@render children()}</h3>
  {@render action?.()}
</div>

<style>
  .heading {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-2);
    min-height: 26px;
  }

  h3 {
    margin: 0;
    font-size: var(--fs-small);
    font-weight: 500;
  }
</style>
