<!--
  CollectionTree — the sidebar's collections, nested. Each can be opened,
  renamed or deleted, and have another made inside it.
-->
<script lang="ts">
  import Pencil from "@lucide/svelte/icons/pencil";
  import Plus from "@lucide/svelte/icons/plus";
  import X from "@lucide/svelte/icons/x";
  import type { CollectionNode } from "#lib/collections.ts";
  import { IconButton, InlineEdit, SectionHeading, TreeRow } from "#lib/ui/index.ts";

  interface Props {
    tree: CollectionNode[];
    /** The collection being shown, if one is. */
    currentId: number | null;
    onopen: (id: number) => void;
    oncreate: (name: string, parentId: number | null) => void;
    onrename: (id: number, name: string) => void;
    ondelete: (node: CollectionNode) => void;
  }

  let { tree, currentId, onopen, oncreate, onrename, ondelete }: Props = $props();

  type Editing = { kind: "new"; parentId: number | null } | { kind: "rename"; id: number };

  let editing = $state<Editing | null>(null);
  let collapsedIds = $state(new Set<number>());

  function commitName(name: string) {
    const finished = editing;
    editing = null;
    if (finished?.kind === "new") oncreate(name, finished.parentId);
    else if (finished?.kind === "rename") onrename(finished.id, name);
  }

  function addInside(id: number) {
    if (collapsedIds.has(id)) toggleCollapsed(id);
    editing = { kind: "new", parentId: id };
  }

  function toggleCollapsed(id: number) {
    const changedIds = new Set(collapsedIds);
    if (!changedIds.delete(id)) changedIds.add(id);
    collapsedIds = changedIds;
  }
</script>

{#snippet nameEditor(label: string, value = "", depth = 0)}
  <InlineEdit {label} {value} {depth} oncommit={commitName} oncancel={() => (editing = null)} />
{/snippet}

{#snippet branch(nodes: CollectionNode[], depth: number)}
  <ul>
    {#each nodes as node (node.id)}
      {@const isExpanded = !collapsedIds.has(node.id)}
      <li>
        {#if editing?.kind === "rename" && editing.id === node.id}
          {@render nameEditor("Collection name", node.name, depth)}
        {:else}
          <TreeRow
            label={node.name}
            count={node.totalBooks}
            {depth}
            current={node.id === currentId}
            expanded={node.children.length > 0 ? isExpanded : undefined}
            ontoggle={() => toggleCollapsed(node.id)}
            onselect={() => onopen(node.id)}
          >
            {#snippet tools()}
              <IconButton
                icon={Plus}
                size="small"
                label={`New collection inside ${node.name}`}
                title="New collection inside"
                onclick={() => addInside(node.id)}
              />
              <IconButton
                icon={Pencil}
                size="small"
                label={`Rename ${node.name}`}
                title="Rename"
                onclick={() => (editing = { kind: "rename", id: node.id })}
              />
              <IconButton
                icon={X}
                size="small"
                label={`Delete ${node.name}`}
                title="Delete"
                onclick={() => ondelete(node)}
              />
            {/snippet}
          </TreeRow>
        {/if}
        {#if editing?.kind === "new" && editing.parentId === node.id}
          {@render nameEditor("New collection name", "", depth + 1)}
        {/if}
        {#if node.children.length > 0 && isExpanded}
          {@render branch(node.children, depth + 1)}
        {/if}
      </li>
    {/each}
  </ul>
{/snippet}

<SectionHeading>
  Collections
  {#snippet action()}
    <IconButton
      icon={Plus}
      size="small"
      label="New collection"
      onclick={() => (editing = { kind: "new", parentId: null })}
    />
  {/snippet}
</SectionHeading>
{#if editing?.kind === "new" && editing.parentId === null}
  {@render nameEditor("New collection name")}
{/if}
{#if tree.length === 0 && editing?.kind !== "new"}
  <p class="hint">Folders become collections on their first scan.</p>
{:else}
  {@render branch(tree, 0)}
{/if}
