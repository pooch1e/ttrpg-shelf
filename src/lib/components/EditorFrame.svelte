<!--
  EditorFrame — what every editor in the sheet shares: Back, the tools for
  the thing being edited, and its problems. Problems show at the bottom, so
  they never push down the text being typed, and stay in view while a long
  editor scrolls.
-->
<script lang="ts">
  import ArrowLeft from "@lucide/svelte/icons/arrow-left";
  import type { Snippet } from "svelte";
  import { Button, Callout } from "#lib/ui/index.ts";

  interface Props {
    /** What's wrong, if anything is. */
    problem: string | null;
    onback: () => void;
    /** Buttons for the whole thing being edited, such as Delete. */
    tools: Snippet;
    children: Snippet;
  }

  let { problem, onback, tools, children }: Props = $props();
</script>

<div class="editor">
  <div class="header">
    <Button variant="ghost" icon={ArrowLeft} onclick={onback}>Back</Button>
    <span>{@render tools()}</span>
  </div>
  {@render children()}
  {#if problem}<div class="problem"><Callout alert>{problem}</Callout></div>{/if}
</div>

<style>
  .editor {
    display: flex;
    flex: 1;
    flex-direction: column;
    gap: var(--space-2);
  }

  .header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin-left: calc(-1 * var(--space-2));
  }

  .problem {
    position: sticky;
    bottom: 0;
    /* The callout is see-through, so the editor would show behind it. */
    background: var(--bg-side);
  }
</style>
