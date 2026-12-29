<!--
  Badge — a short status word beside a title, such as "Missing". It says the
  status in words, so colour is never the only signal.
-->
<script lang="ts">
  import type { Snippet } from "svelte";

  let { children }: { children: Snippet } = $props();
</script>

<span class="badge">{@render children()}</span>

<style>
  .badge {
    flex: none;
    padding: 2px 5px;
    border-radius: var(--radius-s);
    background: var(--danger-soft);
    color: var(--danger-text);
    font-size: 11px;
    font-weight: 500;
    line-height: 1.2;
  }
</style>
