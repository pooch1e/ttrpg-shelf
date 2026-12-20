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
  } from "$lib/api";
  import { buildTree, collectionPaths, type CollectionNode } from "$lib/collections";
  import { formatDate, formatSize } from "$lib/format";
  import Inspector from "$lib/components/Inspector.svelte";
  import Sidebar, { type View } from "$lib/components/Sidebar.svelte";
  import { dicePanel, toggleDicePanel } from "$lib/dice-panel.svelte";

  const SORT_STORAGE_KEY = "shelf.sort";
  const TEXT_DEBOUNCE_MS = 150;
  const SORT_LABELS: Record<SortKey, string> = {
    title: "Title",
    dateAdded: "Date added",
    lastOpened: "Last opened",
    size: "Size",
  };

  let roots = $state<Root[]>([]);
  let books = $state<Book[]>([]);
  let tags = $state<Tag[]>([]);
  let collections = $state<Collection[]>([]);
  let totalBooks = $state(0);
  let missingCount = $state(0);

  let view = $state<View>({ kind: "all" });
  let selectedTags = $state<number[]>([]);
  let tagMode = $state<TagMode>("all");
  let sort = $state<SortKey>(loadSort());
  let text = $state("");

  let selected = $state(new Set<string>());
  let anchorIndex: number | null = null;

  let scanning = $state(false);
  let report = $state<ScanReport | null>(null);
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

  async function runScan() {
    scanning = true;
    error = null;
    try {
      report = await rescan();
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

  function setView(next: View) {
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
      await runScan();
    }
  });

  function reportSummary(r: ScanReport): string {
    const parts = [];
    if (r.added) parts.push(`${r.added} added`);
    if (r.updated) parts.push(`${r.updated} updated`);
    if (r.missing) parts.push(`${r.missing} missing`);
    if (r.failed) parts.push(`${r.failed} unreadable`);
    return parts.length ? parts.join(" · ") : "Up to date";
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
      <div class="actions">
        <button onclick={toggleDicePanel} aria-pressed={dicePanel.open} title="Dice roller (⌘D)">Dice</button>
        {#if roots.length > 0}
          <button onclick={() => (showFolders = !showFolders)} aria-expanded={showFolders}>
            {roots.length} folder{roots.length === 1 ? "" : "s"}
          </button>
          <button onclick={runScan} disabled={scanning}>{scanning ? "Scanning…" : "Rescan"}</button>
        {/if}
        <button class="primary" onclick={addFolders} disabled={scanning}>Add folder</button>
      </div>
    </header>

    {#if showFolders && roots.length > 0}
      <ul class="folders">
        {#each roots as root (root.id)}
          <li>
            <span class="path" title={root.path}>{root.path}</span>
            <button onclick={() => forget(root)} disabled={scanning}>Remove</button>
          </li>
        {/each}
      </ul>
    {/if}

    {#if error}
      <p class="notice error" role="alert">{error}</p>
    {/if}
    {#if report && !scanning}
      <p class="notice">
        {reportSummary(report)}
        {#if report.unreachableRoots.length > 0}
          <span class="warn">
            · Couldn't reach {report.unreachableRoots.join(", ")}; its books were left as they were.
          </span>
        {/if}
      </p>
    {/if}

    {#if roots.length === 0}
      <div class="empty">
        <h2>Your shelf is empty</h2>
        <p>Add a folder of PDFs to get started. Files stay where they are and are never changed.</p>
        <button class="primary" onclick={addFolders}>Add folder</button>
      </div>
    {:else}
      <div class="toolbar">
        <input
          type="search"
          placeholder="Filter by title"
          aria-label="Filter by title"
          bind:value={text}
          oninput={onTextInput}
        />
        <label>
          Sort
          <select bind:value={sort} onchange={changeSort}>
            {#each Object.entries(SORT_LABELS) as [key, label] (key)}
              <option value={key}>{label}</option>
            {/each}
          </select>
        </label>
        {#if filtering}
          <button class="link" onclick={clearFilters}>Clear filters</button>
        {/if}
        <span class="count">{books.length} book{books.length === 1 ? "" : "s"}</span>
      </div>

      {#if books.length === 0}
        <div class="empty">
          <p>
            {#if scanning}
              Scanning your folders…
            {:else if filtering}
              No books match these filters.
            {:else if view.kind === "collection"}
              This collection is empty. Select books and add them from the panel on the right.
            {:else}
              No PDFs found in your folders yet.
            {/if}
          </p>
        </div>
      {:else}
        <table>
          <thead>
            <tr>
              <th class="check">
                <input
                  type="checkbox"
                  aria-label="Select all"
                  checked={selected.size > 0 && selected.size === books.length}
                  indeterminate={selected.size > 0 && selected.size < books.length}
                  onchange={toggleAll}
                />
              </th>
              <th>Title</th>
              <th class="num">Size</th>
              <th>Added</th>
              <th>Last opened</th>
            </tr>
          </thead>
          <tbody>
            {#each books as book, index (book.id)}
              <tr
                class:selected={selected.has(book.id)}
                class:missing={book.missing}
                onclick={(e) => selectRow(e, index)}
                ondblclick={() => openReader(book)}
              >
                <td class="check">
                  <input
                    type="checkbox"
                    aria-label={`Select ${book.title}`}
                    checked={selected.has(book.id)}
                    onclick={(e) => e.stopPropagation()}
                    onchange={() => toggleSelected(book.id, index)}
                  />
                </td>
                <td class="title">
                  {#if book.missing}
                    <span title={book.path}>{book.title}</span>
                  {:else}
                    <a
                      href={`/read?id=${encodeURIComponent(book.id)}`}
                      title={book.path}
                      onclick={(e) => e.stopPropagation()}
                    >
                      {book.title}
                    </a>
                  {/if}
                  {#if book.lastPage}<span class="progress">p. {book.lastPage}</span>{/if}
                  {#each book.tags as tag (tag.id)}
                    <span class="tag">#{tag.name}</span>
                  {/each}
                </td>
                <td class="num">{formatSize(book.size)}</td>
                <td>{formatDate(book.addedAt)}</td>
                <td>{formatDate(book.lastOpenedAt)}</td>
              </tr>
            {/each}
          </tbody>
        </table>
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

<style>
  .library {
    display: grid;
    grid-template-columns: 250px minmax(0, 1fr);
    height: 100vh;
  }

  .library.inspecting {
    grid-template-columns: 250px minmax(0, 1fr) 290px;
  }

  .library:not(:has(:global(.sidebar))) {
    grid-template-columns: minmax(0, 1fr);
  }

  main {
    overflow-y: auto;
    padding: var(--space-5);
  }

  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-3);
    margin-bottom: var(--space-4);
  }

  h1 {
    min-width: 0;
    margin: 0;
    font: 600 24px/1.15 var(--font-title);
    overflow-wrap: anywhere;
  }

  .actions {
    display: flex;
    flex-shrink: 0;
    gap: var(--space-2);
  }

  .folders {
    list-style: none;
    margin: 0 0 var(--space-4);
    padding: var(--space-2);
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: var(--radius);
  }

  .folders li {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    padding: var(--space-1) var(--space-2);
  }

  .path {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    color: var(--text-muted);
    direction: rtl;
    text-align: left;
  }

  .notice {
    margin: 0 0 var(--space-3);
    color: var(--text-muted);
    font-size: 13px;
  }

  .notice.error,
  .warn {
    color: var(--danger);
  }

  .toolbar {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    margin-bottom: var(--space-3);
  }

  .toolbar input {
    flex: 1;
    max-width: 320px;
  }

  .toolbar label {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    color: var(--text-muted);
  }

  .link {
    border: none;
    background: none;
    color: var(--accent);
    padding: 0;
  }

  .link:hover:not(:disabled) {
    background: none;
    text-decoration: underline;
  }

  .count {
    margin-left: auto;
    color: var(--text-muted);
    font-variant-numeric: tabular-nums;
  }

  table {
    width: 100%;
    border-collapse: collapse;
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: var(--radius);
    overflow: hidden;
  }

  th {
    text-align: left;
    font-weight: 500;
    color: var(--text-muted);
    font-size: 12px;
    text-transform: uppercase;
    letter-spacing: 0.04em;
    background: var(--surface-2);
  }

  th,
  td {
    padding: var(--space-2) var(--space-3);
    border-bottom: 1px solid var(--border);
    white-space: nowrap;
  }

  .check {
    width: 1px;
    padding-right: 0;
  }

  tbody tr:last-child td {
    border-bottom: none;
  }

  tbody tr {
    cursor: default;
    user-select: none;
  }

  tbody tr:hover {
    background: var(--surface-2);
  }

  tbody tr.selected {
    background: color-mix(in srgb, var(--accent) 12%, transparent);
  }

  tr.missing td {
    color: var(--text-muted);
  }

  td.title {
    white-space: normal;
    width: 100%;
  }

  td a {
    color: inherit;
    text-decoration: none;
    font-weight: 500;
    cursor: pointer;
  }

  td a:hover {
    text-decoration: underline;
  }

  .progress,
  .tag {
    margin-left: var(--space-2);
    color: var(--text-muted);
    font-size: 12px;
  }

  .tag {
    color: var(--accent);
  }

  .num {
    text-align: right;
    font-variant-numeric: tabular-nums;
  }

  .empty {
    text-align: center;
    padding: 64px var(--space-4);
    color: var(--text-muted);
  }

  .empty h2 {
    font: 600 20px var(--font-title);
    color: var(--text);
    margin: 0 0 var(--space-2);
  }

  .empty p {
    margin: 0 0 var(--space-4);
  }
</style>
