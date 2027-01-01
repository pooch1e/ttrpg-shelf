<!--
  ReaderOutline — the open book's own table of contents, nested as the book has it.
-->
<script lang="ts">
  import type { OutlineNode } from "#lib/pdf.ts";
  import { TreeRow } from "#lib/ui/index.ts";

  let { nodes, onselect }: { nodes: OutlineNode[]; onselect: (node: OutlineNode) => void } = $props();
</script>

{#snippet branch(children: OutlineNode[], depth: number)}
  <ul>
    {#each children as node, index (index)}
      <li>
        <TreeRow label={node.title} {depth} disabled={!node.dest} onselect={() => onselect(node)} />
        {#if node.items.length > 0}
          {@render branch(node.items, depth + 1)}
        {/if}
      </li>
    {/each}
  </ul>
{/snippet}

<nav class="outline" aria-label="Outline">
  {@render branch(nodes, 0)}
</nav>

<style>
  .outline {
    flex-shrink: 0;
    width: 250px;
    padding: var(--space-2);
    overflow-y: auto;
    border-right: 1px solid var(--line);
  }

  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }
</style>
