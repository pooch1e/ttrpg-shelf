<!--
  Sidebar — the library's navigation: all books, missing books when there are
  any, the collections, and the tags to filter by.
-->
<script lang="ts">
  import type { Tag, TagMode } from "#lib/api.ts";
  import type { CollectionNode } from "#lib/collections.ts";
  import CollectionTree from "#lib/components/CollectionTree.svelte";
  import TagFilters from "#lib/components/TagFilters.svelte";
  import type { LibraryView } from "#lib/library-view.ts";
  import { TreeRow } from "#lib/ui/index.ts";

  interface Props {
    view: LibraryView;
    tree: CollectionNode[];
    tags: Tag[];
    selectedTags: number[];
    tagMode: TagMode;
    totalBooks: number;
    missingCount: number;
    onview: (view: LibraryView) => void;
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
</script>

<nav class="sidebar" aria-label="Library">
  <section>
    <TreeRow
      label="All books"
      count={totalBooks}
      current={view.kind === "all"}
      onselect={() => onview({ kind: "all" })}
    />
    {#if missingCount > 0}
      <TreeRow
        label="Missing"
        count={missingCount}
        current={view.kind === "missing"}
        onselect={() => onview({ kind: "missing" })}
      />
    {/if}
  </section>

  <section>
    <CollectionTree
      {tree}
      currentId={view.kind === "collection" ? view.id : null}
      onopen={(id) => onview({ kind: "collection", id })}
      oncreate={oncreatecollection}
      onrename={onrenamecollection}
      ondelete={ondeletecollection}
    />
  </section>

  <section>
    <TagFilters
      {tags}
      {selectedTags}
      {tagMode}
      ontoggle={ontoggletag}
      onmode={ontagmode}
      onrename={onrenametag}
      ondelete={ondeletetag}
    />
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

  /* The lists and hints are in the components for each section. */
  section :global(ul) {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  section > :global(.hint) {
    margin: 0;
    padding: 0 var(--space-2);
    color: var(--text-2);
    font-size: var(--fs-smaller);
  }
</style>
