<!--
  EditorFrame — what every editor in the sheet shares: Back, the tools for the
  thing being edited, and what's wrong with it, if anything.
-->
<script lang="ts">
  import ArrowLeft from "@lucide/svelte/icons/arrow-left";
  import type { Snippet } from "svelte";
  import StickyProblem from "#lib/components/StickyProblem.svelte";
  import { Button } from "#lib/ui/index.ts";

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
  <StickyProblem {problem} />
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
</style>
