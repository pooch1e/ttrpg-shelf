<!--
  Sidebar — the library's navigation: all books, the collection tree (with
  create, rename and delete), tag filters with a match-all/any toggle, and the
  missing-books view when there are any.
-->
<script lang="ts" module>
  export type View = { kind: "all" } | { kind: "collection"; id: number } | { kind: "missing" };
</script>

<script lang="ts">
  import Pencil from "@lucide/svelte/icons/pencil";
  import Plus from "@lucide/svelte/icons/plus";
  import X from "@lucide/svelte/icons/x";
  import type { Tag, TagMode } from "#lib/api.ts";
  import type { CollectionNode } from "#lib/collections.ts";
  import { IconButton, InlineEdit, SectionHeading, SegmentedControl, TreeRow } from "#lib/ui/index.ts";

  interface Props {
    view: View;
    tree: CollectionNode[];
    tags: Tag[];
    selectedTags: number[];
    tagMode: TagMode;
    totalBooks: number;
    missingCount: number;
    onview: (view: View) => void;
    ontoggletag: (id: number) => void;
    ontagmode: (mode: TagMode) => void;
    oncreatecollection: (name: string, parentId: number | null) => void;
    onrenamecollection: (id: number, name: string) => void;
    ondeletecollection: (node: CollectionNode) => void;
    onrenametag: (id: number, name: string) => void;
    ondeletetag: (tag: Tag) => void;
  }

  let {
    view,
    tree,
    tags,
    selectedTags,
    tagMode,
    totalBooks,
    missingCount,
    onview,
    ontoggletag,
    ontagmode,
    oncreatecollection,
    onrenamecollection,
    ondeletecollection,
    onrenametag,
    ondeletetag,
  }: Props = $props();

  type Editing =
    | { kind: "new-collection"; parentId: number | null }
    | { kind: "rename-collection"; id: number }
    | { kind: "rename-tag"; id: number };

  let editing = $state<Editing | null>(null);
  let collapsed = $state(new Set<number>());

  const TAG_MODES: { value: TagMode; label: string }[] = [
    { value: "all", label: "All" },
    { value: "any", label: "Any" },
  ];

  function commit(name: string) {
    const current = editing;
    editing = null;
    if (!current) return;
    if (current.kind === "new-collection") oncreatecollection(name, current.parentId);
    else if (current.kind === "rename-collection") onrenamecollection(current.id, name);
    else onrenametag(current.id, name);
  }

  function addInside(node: CollectionNode) {
    collapsed = new Set([...collapsed].filter((id) => id !== node.id));
    editing = { kind: "new-collection", parentId: node.id };
  }

  function toggleCollapsed(id: number) {
    const next = new Set(collapsed);
    if (!next.delete(id)) next.add(id);
    collapsed = next;
  }

  const isCurrent = (target: View) =>
    view.kind === target.kind && (view.kind !== "collection" || view.id === (target as { id: number }).id);
</script>

{#snippet editor(label: string, value = "", depth = 0)}
  <InlineEdit {label} {value} {depth} oncommit={commit} oncancel={() => (editing = null)} />
{/snippet}

{#snippet branch(nodes: CollectionNode[], depth: number)}
  <ul>
    {#each nodes as node (node.id)}
      {@const open = !collapsed.has(node.id)}
      <li>
        {#if editing?.kind === "rename-collection" && editing.id === node.id}
          {@render editor("Collection name", node.name, depth)}
        {:else}
          <TreeRow
            label={node.name}
            count={node.totalBooks}
            {depth}
            current={isCurrent({ kind: "collection", id: node.id })}
            expanded={node.children.length > 0 ? open : undefined}
            ontoggle={() => toggleCollapsed(node.id)}
            onselect={() => onview({ kind: "collection", id: node.id })}
          >
            {#snippet tools()}
              <IconButton
                icon={Plus}
                size="small"
                label={`New collection inside ${node.name}`}
                title="New collection inside"
                onclick={() => addInside(node)}
              />
              <IconButton
                icon={Pencil}
                size="small"
                label={`Rename ${node.name}`}
                title="Rename"
                onclick={() => (editing = { kind: "rename-collection", id: node.id })}
              />
              <IconButton
                icon={X}
                size="small"
                label={`Delete ${node.name}`}
                title="Delete"
                onclick={() => ondeletecollection(node)}
              />
            {/snippet}
          </TreeRow>
        {/if}
        {#if editing?.kind === "new-collection" && editing.parentId === node.id}
          {@render editor("New collection name", "", depth + 1)}
        {/if}
        {#if node.children.length > 0 && open}
          {@render branch(node.children, depth + 1)}
        {/if}
      </li>
    {/each}
  </ul>
{/snippet}

<nav class="sidebar" aria-label="Library">
  <section>
    <TreeRow
      label="All books"
      count={totalBooks}
      current={isCurrent({ kind: "all" })}
      onselect={() => onview({ kind: "all" })}
    />
    {#if missingCount > 0}
      <TreeRow
        label="Missing"
        count={missingCount}
        current={isCurrent({ kind: "missing" })}
        onselect={() => onview({ kind: "missing" })}
      />
    {/if}
  </section>

  <section>
    <SectionHeading>
      Collections
      {#snippet action()}
        <IconButton
          icon={Plus}
          size="small"
          label="New collection"
          onclick={() => (editing = { kind: "new-collection", parentId: null })}
        />
      {/snippet}
    </SectionHeading>
    {#if editing?.kind === "new-collection" && editing.parentId === null}
      {@render editor("New collection name")}
    {/if}
    {#if tree.length === 0 && editing?.kind !== "new-collection"}
      <p class="hint">Folders become collections on their first scan.</p>
    {:else}
      {@render branch(tree, 0)}
    {/if}
  </section>

  <section>
    <SectionHeading>
      Tags
      {#snippet action()}
        {#if selectedTags.length > 1}
          <SegmentedControl label="Match tags" options={TAG_MODES} value={tagMode} onchange={ontagmode} />
        {/if}
      {/snippet}
    </SectionHeading>
    {#if tags.length === 0}
      <p class="hint">Select books and add tags in the panel on the right.</p>
    {:else}
      <ul>
        {#each tags as tag (tag.id)}
          <li>
            {#if editing?.kind === "rename-tag" && editing.id === tag.id}
              {@render editor("Tag name", tag.name)}
            {:else}
              <TreeRow
                label={`#${tag.name}`}
                count={tag.bookCount}
                pressed={selectedTags.includes(tag.id)}
                onselect={() => ontoggletag(tag.id)}
              >
                {#snippet tools()}
                  <IconButton
                    icon={Pencil}
                    size="small"
                    label={`Rename tag ${tag.name}`}
                    title="Rename"
                    onclick={() => (editing = { kind: "rename-tag", id: tag.id })}
                  />
                  <IconButton
                    icon={X}
                    size="small"
                    label={`Delete tag ${tag.name}`}
                    title="Delete"
                    onclick={() => ondeletetag(tag)}
                  />
                {/snippet}
              </TreeRow>
            {/if}
          </li>
        {/each}
      </ul>
    {/if}
  </section>
</nav>

<style>
  .sidebar {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    padding: var(--space-3);
    overflow-y: auto;
    border-right: 1px solid var(--line);
    background: var(--bg-side);
  }

  section > :global(.heading) {
    padding: 0 var(--space-2);
  }

  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .hint {
    margin: 0;
    padding: 0 var(--space-2);
    color: var(--text-2);
    font-size: var(--fs-smaller);
  }
</style>
