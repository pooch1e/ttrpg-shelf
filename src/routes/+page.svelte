<!--
  Library view — manages linked folders, rescans them (once on launch and on
  demand), and lists the catalogued books with sorting and a title filter.
  Selecting a book opens it in the reader.
-->
<script lang="ts" module>
  let scannedThisSession = false;
</script>

<script lang="ts">
  import { onMount } from "svelte";
  import { goto } from "$app/navigation";
  import { open } from "@tauri-apps/plugin-dialog";
  import {
    addRoot,
    errorMessage,
    listBooks,
    listRoots,
    removeRoot,
    rescan,
    type Book,
    type Root,
    type ScanReport,
    type SortKey,
  } from "$lib/api";
  import { formatDate, formatSize } from "$lib/format";

  const SORT_STORAGE_KEY = "shelf.sort";
  const SORT_LABELS: Record<SortKey, string> = {
    title: "Title",
    dateAdded: "Date added",
    lastOpened: "Last opened",
    size: "Size",
  };

  let roots = $state<Root[]>([]);
  let books = $state<Book[]>([]);
  let sort = $state<SortKey>(loadSort());
  let filter = $state("");
  let scanning = $state(false);
  let report = $state<ScanReport | null>(null);
  let error = $state<string | null>(null);
  let showFolders = $state(false);

  let visible = $derived.by(() => {
    const needle = filter.trim().toLowerCase();
    return needle ? books.filter((b) => b.title.toLowerCase().includes(needle)) : books;
  });

  function loadSort(): SortKey {
    try {
      const saved = localStorage.getItem(SORT_STORAGE_KEY);
      if (saved && saved in SORT_LABELS) return saved as SortKey;
    } catch {
      // Storage can be unavailable; the default sort is fine.
    }
    return "title";
  }

  async function refresh() {
    try {
      [roots, books] = await Promise.all([listRoots(), listBooks(sort)]);
    } catch (err) {
      error = errorMessage(err);
    }
  }

  async function runScan() {
    scanning = true;
    error = null;
    try {
      report = await rescan();
      await refresh();
    } catch (err) {
      error = errorMessage(err);
    } finally {
      scanning = false;
    }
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

  async function forget(root: Root) {
    try {
      await removeRoot(root.id);
      await refresh();
    } catch (err) {
      error = errorMessage(err);
    }
  }

  async function changeSort() {
    try {
      localStorage.setItem(SORT_STORAGE_KEY, sort);
    } catch {
      // Not remembering the sort is harmless.
    }
    await refresh();
  }

  function openReader(book: Book) {
    goto(`/read?id=${encodeURIComponent(book.id)}`);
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

<div class="library">
  <header>
    <h1>Shelf</h1>
    <div class="actions">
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
      <input type="search" placeholder="Filter by title" bind:value={filter} aria-label="Filter by title" />
      <label>
        Sort
        <select bind:value={sort} onchange={changeSort}>
          {#each Object.entries(SORT_LABELS) as [key, label] (key)}
            <option value={key}>{label}</option>
          {/each}
        </select>
      </label>
      <span class="count">{visible.length} of {books.length}</span>
    </div>

    {#if books.length === 0}
      <div class="empty">
        <p>{scanning ? "Scanning your folders…" : "No PDFs found in your folders yet."}</p>
      </div>
    {:else if visible.length === 0}
      <div class="empty"><p>No titles match “{filter}”.</p></div>
    {:else}
      <table>
        <thead>
          <tr>
            <th>Title</th>
            <th class="num">Size</th>
            <th>Added</th>
            <th>Last opened</th>
          </tr>
        </thead>
        <tbody>
          {#each visible as book (book.id)}
            <tr onclick={() => openReader(book)}>
              <td>
                <a
                  href={`/read?id=${encodeURIComponent(book.id)}`}
                  title={book.path}
                  onclick={(e) => e.stopPropagation()}
                >
                  {book.title}
                </a>
                {#if book.lastPage}<span class="progress">p. {book.lastPage}</span>{/if}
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
</div>

<style>
  .library {
    max-width: 1100px;
    margin: 0 auto;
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
    font: 600 26px/1.1 var(--font-title);
    margin: 0;
  }

  .actions {
    display: flex;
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

  tbody tr:last-child td {
    border-bottom: none;
  }

  tbody tr {
    cursor: pointer;
  }

  tbody tr:hover {
    background: var(--surface-2);
  }

  td:first-child {
    white-space: normal;
    width: 100%;
  }

  td a {
    color: inherit;
    text-decoration: none;
    font-weight: 500;
  }

  .progress {
    margin-left: var(--space-2);
    color: var(--text-muted);
    font-size: 12px;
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
