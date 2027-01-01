<!--
  RecapInProgress — a recap as it's being written, before it's split into parts
  that can be edited.
-->
<script lang="ts">
  import { followEnd } from "#lib/assistant/follow-end.ts";
  import { Button } from "#lib/ui/index.ts";

  let { text, onstop }: { text: string; onstop: () => void } = $props();
</script>

<div {@attach followEnd}>
  {#if text}<p class="text">{text}</p>{/if}
  <p role="status">{text ? "Writing the recap…" : "Reading the transcript…"}</p>
  <Button onclick={onstop}>Stop</Button>
</div>

<style>
  p {
    margin: 0 0 var(--space-2);
    color: var(--text-2);
    font-size: var(--fs-smaller);
  }

  .text {
    margin: var(--space-2) 0 var(--space-3);
    color: var(--text);
    font-size: inherit;
    line-height: 1.5;
    overflow-wrap: anywhere;
    white-space: pre-wrap;
  }
</style>
