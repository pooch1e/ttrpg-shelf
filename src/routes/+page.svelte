<!--
  Library view — lists the books in the linked folders. The sidebar chooses
  which to show, and selecting books opens the inspector to edit their tags and
  collections. A book's title opens the reader.
-->
<script lang="ts">
  import { onMount } from "svelte";
  import FolderPlus from "@lucide/svelte/icons/folder-plus";
  import { goto } from "$app/navigation";
  import type { Book } from "#lib/api.ts";
  import { buildTree, collectionPaths } from "#lib/collections.ts";
  import BookTable from "#lib/components/BookTable.svelte";
  import Inspector from "#lib/components/Inspector.svelte";
  import LibraryHeader from "#lib/components/LibraryHeader.svelte";
  import LibraryToolbar from "#lib/components/LibraryToolbar.svelte";
  import NoBooks from "#lib/components/NoBooks.svelte";
  import Sidebar from "#lib/components/Sidebar.svelte";
  import { plural } from "#lib/format.ts";
  import { createLibraryEdits } from "#lib/library-edits.ts";
  import { createLibrary } from "#lib/library.svelte.ts";
  import { Button, Callout, EmptyState, Toast } from "#lib/ui/index.ts";

  const TYPING_PAUSE_MS = 150;

  const library = createLibrary();
  const edits = createLibraryEdits(library);
  const { filters, selection } = library;
  let typingTimer: ReturnType<typeof setTimeout> | undefined;

  let { roots, books, tags, collections, isScanning } = $derived(library);
  let paths = $derived(collectionPaths(collections));
  let bookIds = $derived(books.map((book) => book.id));
  let selectedBooks = $derived(books.filter((book) => selection.ids.has(book.id)));
  let heading = $derived.by(() => {
    if (roots.length === 0) return "Shelf";
    if (filters.view.kind === "collection") return paths.get(filters.view.id) ?? "";
    return filters.view.kind === "missing" ? "Missing books" : "All books";
  });

  function filterBy(changeFilters: () => void) {
    changeFilters();
    void library.refresh();
  }

  function filterByText(text: string) {
    filters.text = text;
    clearTimeout(typingTimer);
    typingTimer = setTimeout(library.refresh, TYPING_PAUSE_MS);
  }

  function openReader(book: Book) {
    if (!book.missing) goto(`/read?id=${encodeURIComponent(book.id)}`);
  }

  function onkeydown(event: KeyboardEvent) {
    if (event.key === "Escape" && !(event.target instanceof HTMLInputElement)) selection.clear();
  }

  onMount(library.start);
</script>

<svelte:window {onkeydown} />

<div class="library" class:inspecting={selectedBooks.length > 0}>
  {#if roots.length > 0}
    <Sidebar
      view={filters.view}
      tree={buildTree(collections)}
      {tags}
      selectedTags={filters.selectedTags}
      tagMode={filters.tagMode}
      totalBooks={library.totalBooks}
      missingCount={library.missingCount}
      onview={(view) => {
        selection.clear();
        filterBy(() => (filters.view = view));
      }}
      ontoggletag={(id) => filterBy(() => filters.toggleTag(id))}
      ontagmode={(mode) => filterBy(() => (filters.tagMode = mode))}
      oncreatecollection={edits.createCollection}
      onrenamecollection={edits.renameCollection}
      ondeletecollection={edits.deleteCollection}
      onrenametag={edits.renameTag}
      ondeletetag={edits.deleteTag}
    />
  {/if}

  <main>
    <LibraryHeader
      {heading}
      {roots}
      {isScanning}
      onscan={() => library.scan()}
      onaddfolder={library.addFolders}
      onremovefolder={edits.removeFolder}
    />

    {#if library.error}
      <Callout alert>{library.error}</Callout>
    {/if}
    {#if library.unreachableRoots.length > 0 && !isScanning}
      <Callout>Couldn't reach {library.unreachableRoots.join(", ")}. Its books were left as they were.</Callout>
    {/if}

    {#if roots.length === 0}
      <EmptyState title="Your shelf is empty">
        Add a folder of PDFs to get started. Files stay where they are and are never changed.
        {#snippet action()}
          <Button variant="primary" icon={FolderPlus} onclick={library.addFolders}>Add folder</Button>
        {/snippet}
      </EmptyState>
    {:else}
      <LibraryToolbar
        text={filters.text}
        sort={filters.sort}
        isFiltering={filters.isFiltering}
        status={isScanning ? "Scanning…" : plural(books.length, "book")}
        ontext={filterByText}
        onsort={(sort) => filterBy(() => (filters.sort = sort))}
        onclear={() => filterBy(filters.clear)}
      />
      {#if books.length === 0}
        <NoBooks view={filters.view} isFiltering={filters.isFiltering} {isScanning} />
      {:else}
        <BookTable
          {books}
          selected={selection.ids}
          onrowclick={(event, index) => selection.click(bookIds, index, event)}
          ontoggle={(index) => selection.toggle(bookIds, index)}
          ontoggleall={() => selection.toggleAll(bookIds)}
          onopen={openReader}
        />
      {/if}
    {/if}
  </main>

  {#if selectedBooks.length > 0}
    <Inspector
      books={selectedBooks}
      {tags}
      {collections}
      {paths}
      onaddtag={edits.tagSelected}
      onremovetag={edits.untagSelected}
      onaddcollection={edits.addSelectedTo}
      onremovecollection={edits.removeSelectedFrom}
      onforget={edits.forgetSelected}
      onclose={selection.clear}
    />
  {/if}
</div>

{#if library.toast}
  <Toast message={library.toast} onhide={library.hideToast} />
{/if}

<style>
  .library {
    display: grid;
    grid-template-columns: 250px minmax(0, 1fr);
    height: 100vh;
  }

  .library.inspecting {
    grid-template-columns: 250px minmax(0, 1fr) 290px;
  }

  /* There's no room for both here, so the module covers the inspector until it closes. */
  @media (max-width: 1299px) {
    :global(.sheet-open) .library.inspecting {
      grid-template-columns: 250px minmax(0, 1fr);
    }

    :global(.sheet-open) .library > :global(.inspector) {
      display: none;
    }
  }

  .library:not(:has(:global(.sidebar))) {
    grid-template-columns: minmax(0, 1fr);
  }

  main {
    container-type: inline-size;
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    padding: 0 var(--space-5) var(--space-4);
    overflow-y: auto;
  }

  main > :global(*) {
    flex: none;
  }
</style>
