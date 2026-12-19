<!--
  Sidebar — the library's navigation: all books, the collection tree (with
  create, rename and delete), tag filters with a match-all/any toggle, and the
  missing-books view when there are any.
-->
<script lang="ts" module>
  export type View = { kind: "all" } | { kind: "collection"; id: number } | { kind: "missing" };
</script>

<script lang="ts">
  import type { Tag, TagMode } from "$lib/api";
  import type { CollectionNode } from "$lib/collections";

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
  let draft = $state("");
  let collapsed = $state(new Set<number>());

  function startEdit(next: Editing, initial = "") {
    editing = next;
    draft = initial;
  }

  function commit() {
    const name = draft.trim();
    const current = editing;
    editing = null;
    if (!current || !name) return;
    if (current.kind === "new-collection") oncreatecollection(name, current.parentId);
    else if (current.kind === "rename-collection") onrenamecollection(current.id, name);
    else onrenametag(current.id, name);
  }

  function onEditKey(event: KeyboardEvent) {
    if (event.key === "Enter") commit();
    else if (event.key === "Escape") editing = null;
  }

  function toggleCollapsed(id: number) {
    const next = new Set(collapsed);
    if (!next.delete(id)) next.add(id);
    collapsed = next;
  }

  function focusOnMount(node: HTMLInputElement) {
    node.focus();
    node.select();
  }

  const isCurrent = (target: View) =>
    view.kind === target.kind && (view.kind !== "collection" || view.id === (target as { id: number }).id);
</script>

{#snippet editor(label: string)}
  <input
    class="editor"
    aria-label={label}
    bind:value={draft}
    onkeydown={onEditKey}
    onblur={commit}
    use:focusOnMount
  />
{/snippet}

{#snippet branch(nodes: CollectionNode[], depth: number)}
  <ul role="group">
    {#each nodes as node (node.id)}
      <li>
        {#if editing?.kind === "rename-collection" && editing.id === node.id}
          <div class="row" style:--depth={depth}>{@render editor("Collection name")}</div>
        {:else}
          <div class="row" class:current={isCurrent({ kind: "collection", id: node.id })} style:--depth={depth}>
            {#if node.children.length > 0}
              <button
                class="twisty"
                aria-label={collapsed.has(node.id) ? `Expand ${node.name}` : `Collapse ${node.name}`}
                aria-expanded={!collapsed.has(node.id)}
                onclick={() => toggleCollapsed(node.id)}
              >
                {collapsed.has(node.id) ? "▸" : "▾"}
              </button>
            {:else}
              <span class="twisty-space"></span>
            {/if}
            <button class="item" onclick={() => onview({ kind: "collection", id: node.id })}>
              <span class="name">{node.name}</span>
              <span class="count">{node.totalBooks}</span>
            </button>
            <span class="tools">
              <button
                aria-label={`New collection inside ${node.name}`}
                title="New collection inside"
                onclick={() => startEdit({ kind: "new-collection", parentId: node.id })}>+</button
              >
              <button
                aria-label={`Rename ${node.name}`}
                title="Rename"
                onclick={() => startEdit({ kind: "rename-collection", id: node.id }, node.name)}>✎</button
              >
              <button aria-label={`Delete ${node.name}`} title="Delete" onclick={() => ondeletecollection(node)}
                >×</button
              >
            </span>
          </div>
        {/if}
        {#if editing?.kind === "new-collection" && editing.parentId === node.id}
          <div class="row" style:--depth={depth + 1}>{@render editor("New collection name")}</div>
        {/if}
        {#if node.children.length > 0 && !collapsed.has(node.id)}
          {@render branch(node.children, depth + 1)}
        {/if}
      </li>
    {/each}
  </ul>
{/snippet}

<nav class="sidebar" aria-label="Library">
  <section>
    <div class="row" class:current={isCurrent({ kind: "all" })} style:--depth={0}>
      <button class="item" onclick={() => onview({ kind: "all" })}>
        <span class="name">All books</span>
        <span class="count">{totalBooks}</span>
      </button>
    </div>
    {#if missingCount > 0}
      <div class="row" class:current={isCurrent({ kind: "missing" })} style:--depth={0}>
        <button class="item missing" onclick={() => onview({ kind: "missing" })}>
          <span class="name">Missing</span>
          <span class="count">{missingCount}</span>
        </button>
      </div>
    {/if}
  </section>

  <section>
    <header>
      <h2>Collections</h2>
      <button
        class="add"
        aria-label="New collection"
        title="New collection"
        onclick={() => startEdit({ kind: "new-collection", parentId: null })}>+</button
      >
    </header>
    {#if editing?.kind === "new-collection" && editing.parentId === null}
      <div class="row" style:--depth={0}>{@render editor("New collection name")}</div>
    {/if}
    {#if tree.length === 0 && editing?.kind !== "new-collection"}
      <p class="hint">Folders become collections on their first scan.</p>
    {:else}
      {@render branch(tree, 0)}
    {/if}
  </section>

  <section>
    <header>
      <h2>Tags</h2>
      {#if selectedTags.length > 1}
        <div class="mode" role="radiogroup" aria-label="Match tags">
          <button role="radio" aria-checked={tagMode === "all"} onclick={() => ontagmode("all")}>All</button>
          <button role="radio" aria-checked={tagMode === "any"} onclick={() => ontagmode("any")}>Any</button>
        </div>
      {/if}
    </header>
    {#if tags.length === 0}
      <p class="hint">Select books and add tags in the panel on the right.</p>
    {:else}
      <ul>
        {#each tags as tag (tag.id)}
          <li>
            {#if editing?.kind === "rename-tag" && editing.id === tag.id}
              <div class="row" style:--depth={0}>{@render editor("Tag name")}</div>
            {:else}
              <div class="row" class:current={selectedTags.includes(tag.id)} style:--depth={0}>
                <button class="item" aria-pressed={selectedTags.includes(tag.id)} onclick={() => ontoggletag(tag.id)}>
                  <span class="name">#{tag.name}</span>
                  <span class="count">{tag.bookCount}</span>
                </button>
                <span class="tools">
                  <button
                    aria-label={`Rename tag ${tag.name}`}
                    title="Rename"
                    onclick={() => startEdit({ kind: "rename-tag", id: tag.id }, tag.name)}>✎</button
                  >
                  <button aria-label={`Delete tag ${tag.name}`} title="Delete" onclick={() => ondeletetag(tag)}
                    >×</button
                  >
                </span>
              </div>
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
    gap: var(--space-4);
    padding: var(--space-4) var(--space-2);
    overflow-y: auto;
    background: var(--surface);
    border-right: 1px solid var(--border);
  }

  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 0 var(--space-2) var(--space-1);
  }

  h2 {
    margin: 0;
    font-size: 11px;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    color: var(--text-muted);
  }

  ul {
    list-style: none;
    margin: 0;
    padding: 0;
  }

  .row {
    display: flex;
    align-items: center;
    padding-left: calc(var(--depth) * 14px);
    border-radius: var(--radius);
  }

  .row:hover {
    background: var(--surface-2);
  }

  .row.current {
    background: color-mix(in srgb, var(--accent) 14%, transparent);
  }

  .row button {
    border: none;
    background: none;
    min-height: 26px;
  }

  .item {
    flex: 1;
    min-width: 0;
    display: flex;
    align-items: center;
    gap: var(--space-2);
    padding: 2px var(--space-2);
    text-align: left;
  }

  .item:hover:not(:disabled) {
    background: none;
  }

  .name {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .current .name {
    font-weight: 600;
  }

  .missing .name {
    color: var(--danger);
  }

  .count {
    color: var(--text-muted);
    font-size: 12px;
    font-variant-numeric: tabular-nums;
  }

  .twisty,
  .twisty-space {
    width: 18px;
    flex-shrink: 0;
    padding: 0;
    color: var(--text-muted);
    font-size: 10px;
  }

  .tools {
    display: none;
    flex-shrink: 0;
  }

  .row:hover .tools,
  .row:focus-within .tools {
    display: flex;
  }

  .tools button,
  .add {
    padding: 0 6px;
    color: var(--text-muted);
  }

  .tools button:hover,
  .add:hover {
    color: var(--text);
  }

  .add {
    border: none;
    background: none;
    min-height: 22px;
    font-size: 16px;
    line-height: 1;
  }

  .editor {
    flex: 1;
    min-width: 0;
    margin: 2px var(--space-2);
    min-height: 26px;
  }

  .mode {
    display: flex;
    border: 1px solid var(--border);
    border-radius: var(--radius);
    overflow: hidden;
  }

  .mode button {
    border: none;
    border-radius: 0;
    min-height: 20px;
    padding: 0 var(--space-2);
    font-size: 11px;
    background: none;
  }

  .mode button[aria-checked="true"] {
    background: var(--accent);
    color: var(--accent-text);
  }

  .hint {
    margin: 0;
    padding: 0 var(--space-2);
    color: var(--text-muted);
    font-size: 12px;
  }
</style>
