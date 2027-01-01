<!--
  Library view — manages linked folders, rescans them (once on launch and on
  demand), and lists books filtered by collection, tags and title text. The
  sidebar navigates collections and tags; selecting books opens the inspector
  for editing their tags and collections. A book's title opens the reader.
-->
<script lang="ts" module>
  let scannedThisSession = false;
</script>

<script lang="ts">
  import { onMount } from "svelte";
  import FolderPlus from "@lucide/svelte/icons/folder-plus";
  import RefreshCw from "@lucide/svelte/icons/refresh-cw";
  import Search from "@lucide/svelte/icons/search";
  import { goto } from "$app/navigation";
  import { confirm, open } from "@tauri-apps/plugin-dialog";
  import {
    addRoot,
    addToCollection,
    createCollection,
    deleteCollection,
    deleteTag,
    errorMessage,
    forgetBook,
    listBooks,
    listCollections,
    listRoots,
    listTags,
    removeFromCollection,
    removeRoot,
    renameCollection,
    renameTag,
    rescan,
    tagBooks,
    untagBooks,
    type Book,
    type BookQuery,
    type Collection,
    type Root,
    type ScanReport,
    type SortKey,
    type Tag,
    type TagMode,
  } from "#lib/api.ts";
  import { buildTree, collectionPaths, type CollectionNode } from "#lib/collections.ts";
  import BookTable from "#lib/components/BookTable.svelte";
  import Inspector from "#lib/components/Inspector.svelte";
  import Sidebar from "#lib/components/Sidebar.svelte";
  import type { LibraryView } from "#lib/library-view.ts";
  import { Button, Callout, EmptyState, IconButton, Select, TextField, Toast } from "#lib/ui/index.ts";

  const SORT_STORAGE_KEY = "shelf.sort";
  const TEXT_DEBOUNCE_MS = 150;
  const SORT_LABELS: Record<SortKey, string> = {
    title: "Title",
    dateAdded: "Date added",
    lastOpened: "Last opened",
    size: "Size",
  };
  const SORT_OPTIONS = (Object.keys(SORT_LABELS) as SortKey[]).map((value) => ({ value, label: SORT_LABELS[value] }));

  let roots = $state<Root[]>([]);
  let books = $state<Book[]>([]);
  let tags = $state<Tag[]>([]);
  let collections = $state<Collection[]>([]);
  let totalBooks = $state(0);
  let missingCount = $state(0);

  let view = $state<LibraryView>({ kind: "all" });
  let selectedTags = $state<number[]>([]);
  let tagMode = $state<TagMode>("all");
  let sort = $state<SortKey>(loadSort());
  let text = $state("");

  let selected = $state(new Set<string>());
  let anchorIndex: number | null = null;

  let scanning = $state(false);
  let unreachableRoots = $state<string[]>([]);
  let toast = $state<string | null>(null);
  let error = $state<string | null>(null);
  let showFolders = $state(false);

  let tree = $derived(buildTree(collections));
  let paths = $derived(collectionPaths(collections));
  let selectedBooks = $derived(books.filter((b) => selected.has(b.id)));
  let filtering = $derived(selectedTags.length > 0 || text.trim() !== "");
  let heading = $derived(
    view.kind === "all" ? "All books" : view.kind === "missing" ? "Missing books" : (paths.get(view.id) ?? ""),
  );

  let refreshGeneration = 0;
  let textTimer: ReturnType<typeof setTimeout> | undefined;

  function loadSort(): SortKey {
    try {
      const saved = localStorage.getItem(SORT_STORAGE_KEY);
      if (saved && saved in SORT_LABELS) return saved as SortKey;
    } catch {
      // Storage can be unavailable; the default sort is fine.
    }
    return "title";
  }

  function currentQuery(): BookQuery {
    return {
      sort,
      text: text.trim() || undefined,
      tags: selectedTags,
      tagMode,
      collection: view.kind === "collection" ? view.id : null,
      missing: view.kind === "missing",
    };
  }

  async function refresh() {
    // Responses can arrive out of order while typing; only the newest wins.
    const generation = ++refreshGeneration;
    try {
      const [nextRoots, nextBooks, nextTags, nextCollections, present, missing] = await Promise.all([
        listRoots(),
        listBooks(currentQuery()),
        listTags(),
        listCollections(),
        listBooks({}),
        listBooks({ missing: true }),
      ]);
      if (generation !== refreshGeneration) return;
      roots = nextRoots;
      books = nextBooks;
      tags = nextTags;
      collections = nextCollections;
      totalBooks = present.length;
      missingCount = missing.length;
      pruneStaleSelections();
    } catch (err) {
      error = errorMessage(err);
    }
  }

  function pruneStaleSelections() {
    const tagIds = new Set(tags.map((t) => t.id));
    if (selectedTags.some((id) => !tagIds.has(id))) {
      selectedTags = selectedTags.filter((id) => tagIds.has(id));
      refresh();
    }
    if (view.kind === "collection" && !collections.some((c) => c.id === (view as { id: number }).id)) {
      view = { kind: "all" };
      refresh();
    }
    if (view.kind === "missing" && missingCount === 0) {
      view = { kind: "all" };
      refresh();
    }
    const visible = new Set(books.map((b) => b.id));
    if ([...selected].some((id) => !visible.has(id))) {
      selected = new Set([...selected].filter((id) => visible.has(id)));
    }
  }

  /** Runs a change, reports any failure, and reloads the library either way. */
  async function act(change: () => Promise<unknown>) {
    error = null;
    try {
      await change();
    } catch (err) {
      error = errorMessage(err);
    }
    await refresh();
  }

  /** Scans every folder. A scan nobody asked for stays quiet unless it found something. */
  async function runScan({ quiet = false } = {}) {
    scanning = true;
    error = null;
    try {
      const report = await rescan();
      unreachableRoots = report.unreachableRoots;
      const changes = describeChanges(report);
      if (changes || !quiet) toast = changes || "Up to date";
    } catch (err) {
      error = errorMessage(err);
    } finally {
      scanning = false;
    }
    await refresh();
  }

  async function addFolders() {
    const picked = await open({ directory: true, multiple: true, title: "Add library folders" });
    if (!picked) return;
    try {
      for (const path of Array.isArray(picked) ? picked : [picked]) await addRoot(path);
    } catch (err) {
      error = errorMessage(err);
      return;
    }
    await runScan();
  }

  function setView(next: LibraryView) {
    view = next;
    selected = new Set();
    refresh();
  }

  function toggleTag(id: number) {
    selectedTags = selectedTags.includes(id) ? selectedTags.filter((t) => t !== id) : [...selectedTags, id];
    refresh();
  }

  function setTagMode(mode: TagMode) {
    tagMode = mode;
    refresh();
  }

  function onTextInput() {
    clearTimeout(textTimer);
    textTimer = setTimeout(refresh, TEXT_DEBOUNCE_MS);
  }

  function clearFilters() {
    selectedTags = [];
    text = "";
    refresh();
  }

  async function changeSort() {
    try {
      localStorage.setItem(SORT_STORAGE_KEY, sort);
    } catch {
      // Not remembering the sort is harmless.
    }
    await refresh();
  }

  function selectRow(event: MouseEvent, index: number) {
    const id = books[index].id;
    if (event.shiftKey && anchorIndex != null) {
      const [from, to] = [Math.min(anchorIndex, index), Math.max(anchorIndex, index)];
      selected = new Set(books.slice(from, to + 1).map((b) => b.id));
      return;
    }
    if (event.metaKey || event.ctrlKey) {
      toggleSelected(id, index);
      return;
    }
    selected = selected.size === 1 && selected.has(id) ? new Set() : new Set([id]);
    anchorIndex = index;
  }

  function toggleSelected(id: string, index: number) {
    const next = new Set(selected);
    if (!next.delete(id)) next.add(id);
    selected = next;
    anchorIndex = index;
  }

  function toggleAll() {
    selected = selected.size === books.length ? new Set() : new Set(books.map((b) => b.id));
  }

  const selectedIds = () => [...selected];

  /** Asks before a destructive change; a dialog that fails to open counts as "no". */
  async function confirmed(message: string, title: string, okLabel: string) {
    try {
      return await confirm(message, { title, kind: "warning", okLabel });
    } catch (err) {
      error = errorMessage(err);
      return false;
    }
  }

  async function onDeleteCollection(node: CollectionNode) {
    const nested = node.children.length > 0 ? " Its subcollections will move up a level." : "";
    const message = `Delete the collection “${node.name}”? Books stay in your library.${nested}`;
    if (await confirmed(message, "Delete collection", "Delete")) await act(() => deleteCollection(node.id));
  }

  async function onDeleteTag(tag: Tag) {
    const message = `Delete the tag “${tag.name}” from ${tag.bookCount} book(s)?`;
    if (await confirmed(message, "Delete tag", "Delete")) await act(() => deleteTag(tag.id));
  }

  async function onForget() {
    const ids = selectedIds();
    const what = ids.length === 1 ? "this book" : `${ids.length} books`;
    const message = `Forget ${what}? Tags, collections and reading progress will be deleted.`;
    if (await confirmed(message, "Forget missing books", "Forget")) {
      await act(() => Promise.all(ids.map(forgetBook)));
    }
  }

  async function forget(root: Root) {
    await act(() => removeRoot(root.id));
  }

  function openReader(book: Book) {
    if (!book.missing) goto(`/read?id=${encodeURIComponent(book.id)}`);
  }

  function onKeydown(event: KeyboardEvent) {
    if (event.key === "Escape" && selected.size > 0 && !(event.target instanceof HTMLInputElement)) {
      selected = new Set();
    }
  }

  onMount(async () => {
    await refresh();
    if (!scannedThisSession && roots.length > 0) {
      scannedThisSession = true;
      await runScan({ quiet: true });
    }
  });

  function describeChanges(r: ScanReport): string {
    const parts = [];
    if (r.added) parts.push(`${r.added} added`);
    if (r.updated) parts.push(`${r.updated} updated`);
    if (r.missing) parts.push(`${r.missing} missing`);
    if (r.failed) parts.push(`${r.failed} unreadable`);
    return parts.join(" · ");
  }
</script>

<svelte:window onkeydown={onKeydown} />

<div class="library" class:inspecting={selectedBooks.length > 0}>
  {#if roots.length > 0}
    <Sidebar
      {view}
      {tree}
      {tags}
      {selectedTags}
      {tagMode}
      {totalBooks}
      {missingCount}
      onview={setView}
      ontoggletag={toggleTag}
      ontagmode={setTagMode}
      oncreatecollection={(name, parentId) => act(() => createCollection(name, parentId))}
      onrenamecollection={(id, name) => act(() => renameCollection(id, name))}
      ondeletecollection={onDeleteCollection}
      onrenametag={(id, name) => act(() => renameTag(id, name))}
      ondeletetag={onDeleteTag}
    />
  {/if}

  <main>
    <header>
      <h1>{roots.length > 0 ? heading : "Shelf"}</h1>
      {#if roots.length > 0}
        <Button variant="ghost" onclick={() => (showFolders = !showFolders)} aria-expanded={showFolders}>
          {roots.length} folder{roots.length === 1 ? "" : "s"}
        </Button>
        <IconButton
          icon={RefreshCw}
          label={scanning ? "Scanning…" : "Rescan"}
          onclick={() => runScan()}
          disabled={scanning}
        />
      {/if}
      {#if roots.length > 0}
        <Button variant="primary" icon={FolderPlus} onclick={addFolders} disabled={scanning}>Add folder</Button>
      {/if}
    </header>

    {#if showFolders && roots.length > 0}
      <ul class="folders">
        {#each roots as root (root.id)}
          <li>
            <span class="path" title={root.path}>{root.path}</span>
            <Button
              variant="ghost"
              aria-label={`Remove ${root.path}`}
              onclick={() => forget(root)}
              disabled={scanning}>Remove</Button
            >
          </li>
        {/each}
      </ul>
    {/if}

    {#if error}
      <Callout alert>{error}</Callout>
    {/if}
    {#if unreachableRoots.length > 0 && !scanning}
      <Callout>Couldn't reach {unreachableRoots.join(", ")}. Its books were left as they were.</Callout>
    {/if}

    {#if roots.length === 0}
      <EmptyState title="Your shelf is empty">
        Add a folder of PDFs to get started. Files stay where they are and are never changed.
        {#snippet action()}
          <Button variant="primary" icon={FolderPlus} onclick={addFolders}>Add folder</Button>
        {/snippet}
      </EmptyState>
    {:else}
      <div class="toolbar">
        <div class="search">
          <TextField
            type="search"
            shape="search"
            icon={Search}
            label="Filter by title"
            placeholder="Filter by title"
            bind:value={text}
            oninput={onTextInput}
          />
        </div>
        <Select quiet label="Sort by" options={SORT_OPTIONS} bind:value={sort} onchange={changeSort} />
        {#if filtering}
          <Button variant="ghost" onclick={clearFilters}>Clear filters</Button>
        {/if}
        <span class="count">
          {scanning ? "Scanning…" : `${books.length} book${books.length === 1 ? "" : "s"}`}
        </span>
      </div>

      {#if books.length === 0}
        <EmptyState>
          {#if scanning}
            Scanning your folders…
          {:else if filtering}
            No books match these filters.
          {:else if view.kind === "collection"}
            This collection is empty. Select books and add them from the panel on the right.
          {:else}
            No PDFs found in your folders yet.
          {/if}
        </EmptyState>
      {:else}
        <BookTable
          {books}
          {selected}
          onrowclick={selectRow}
          ontoggle={(index) => toggleSelected(books[index].id, index)}
          ontoggleall={toggleAll}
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
      onaddtag={(name) => act(() => tagBooks(selectedIds(), name))}
      onremovetag={(tagId) => act(() => untagBooks(selectedIds(), tagId))}
      onaddcollection={(id) => act(() => addToCollection(selectedIds(), id))}
      onremovecollection={(id) => act(() => removeFromCollection(selectedIds(), id))}
      onforget={onForget}
      onclose={() => (selected = new Set())}
    />
  {/if}
</div>

{#if toast}
  <Toast message={toast} onhide={() => (toast = null)} />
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

  /* Sticky, so books don't scroll underneath the window's corner buttons. */
  header {
    position: sticky;
    top: 0;
    z-index: 1;
    background: var(--bg-page);
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-1);
    min-height: var(--bar-height);
    padding-right: max(0px, var(--corner-width) - var(--space-4));
  }

  .inspecting header {
    padding-right: 0;
  }

  header > :global(.primary) {
    margin-left: var(--space-2);
  }

  h1 {
    flex: 1 1 160px;
    min-width: 0;
    margin: 0;
    font-family: var(--font-title);
    font-size: var(--fs-title);
    font-weight: 700;
    line-height: var(--lh-title);
    letter-spacing: -0.015em;
    overflow-wrap: anywhere;
  }

  .folders {
    margin: 0;
    padding: var(--space-1);
    border-radius: var(--radius-m);
    background: var(--bg-side);
    list-style: none;
  }

  .folders li {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    padding-left: var(--space-2);
  }

  .path {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    color: var(--text-2);
    text-align: left;
    text-overflow: ellipsis;
    white-space: nowrap;
    direction: rtl;
  }

  .toolbar {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
  }

  .search {
    flex: 1 1 140px;
    max-width: 280px;
  }

  .count {
    margin-left: auto;
    color: var(--text-2);
    font-size: var(--fs-smaller);
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }
</style>
