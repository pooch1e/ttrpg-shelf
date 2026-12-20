<!--
  Reader view — renders a book with pdf.js's PDFViewer (continuous scroll,
  rendering only the pages near the viewport), with zoom, fit-to-width,
  jump-to-page, an outline sidebar, and resume-at-last-page.
-->
<script lang="ts">
  import "pdfjs-dist/web/pdf_viewer.css";
  import { onMount } from "svelte";
  import { page } from "$app/state";
  import type { EventBus, PDFLinkService, PDFViewer } from "pdfjs-dist/web/pdf_viewer.mjs";
  import { errorMessage, openBook, setLastPage, type Book } from "$lib/api";
  import { loadViewer, openDocument, type OutlineNode } from "$lib/pdf";
  import { dicePanel, toggleDicePanel } from "$lib/dice-panel.svelte";

  const SAVE_DELAY_MS = 800;

  const bookId = page.url.searchParams.get("id") ?? "";

  let container: HTMLDivElement;
  let viewer: PDFViewer | undefined;
  let linkService: PDFLinkService | undefined;

  let book = $state<Book | null>(null);
  let error = $state<string | null>(null);
  let loading = $state(true);
  let pageNumber = $state(1);
  let pageCount = $state(0);
  let pageInput = $state("1");
  let scale = $state(1);
  let outline = $state<OutlineNode[]>([]);
  let showOutline = $state(true);

  let saveTimer: ReturnType<typeof setTimeout> | undefined;
  let unsavedPage: number | null = null;

  function scheduleSave(pageNo: number) {
    unsavedPage = pageNo;
    clearTimeout(saveTimer);
    saveTimer = setTimeout(flushSave, SAVE_DELAY_MS);
  }

  function flushSave() {
    clearTimeout(saveTimer);
    if (unsavedPage == null || !book) return;
    const pageNo = unsavedPage;
    unsavedPage = null;
    setLastPage(book.id, pageNo).catch((err) => console.error("saving page failed", err));
  }

  function goToPage(event: SubmitEvent) {
    event.preventDefault();
    const target = Number.parseInt(pageInput, 10);
    if (viewer && target >= 1 && target <= pageCount) {
      viewer.currentPageNumber = target;
    } else {
      pageInput = String(pageNumber);
    }
  }

  function zoomIn() {
    viewer?.increaseScale();
  }

  function zoomOut() {
    viewer?.decreaseScale();
  }

  function fitWidth() {
    if (viewer) viewer.currentScaleValue = "page-width";
  }

  function goToOutline(node: OutlineNode) {
    if (node.dest) linkService?.goToDestination(node.dest);
  }

  function onKeydown(event: KeyboardEvent) {
    if (!(event.metaKey || event.ctrlKey)) return;
    if (event.key === "=" || event.key === "+") zoomIn();
    else if (event.key === "-") zoomOut();
    else if (event.key === "0") fitWidth();
    else return;
    event.preventDefault();
  }

  function wireEvents(eventBus: EventBus, resumeAt: number | null) {
    eventBus.on("pagesinit", () => {
      if (!viewer) return;
      viewer.currentScaleValue = "page-width";
      if (resumeAt && resumeAt > 1) viewer.currentPageNumber = resumeAt;
      loading = false;
    });
    eventBus.on("pagechanging", ({ pageNumber: current }: { pageNumber: number }) => {
      pageNumber = current;
      pageInput = String(current);
      scheduleSave(current);
    });
    eventBus.on("scalechanging", ({ scale: next }: { scale: number }) => {
      scale = next;
    });
  }

  onMount(() => {
    let destroyed = false;
    let loadingTask: ReturnType<typeof openDocument> | undefined;

    (async () => {
      try {
        const opened = await openBook(bookId);
        const { EventBus, PDFLinkService, PDFViewer } = await loadViewer();
        if (destroyed) return;
        book = opened;

        const eventBus = new EventBus();
        linkService = new PDFLinkService({ eventBus });
        viewer = new PDFViewer({ container, eventBus, linkService });
        linkService.setViewer(viewer);
        wireEvents(eventBus, opened.lastPage);

        loadingTask = openDocument(opened.id, opened.size, (err) => {
          if (destroyed || error) return;
          error = `Couldn't read part of the file: ${errorMessage(err)}`;
          loading = false;
        });
        const pdf = await loadingTask.promise;
        if (destroyed) return;
        pageCount = pdf.numPages;
        viewer.setDocument(pdf);
        linkService.setDocument(pdf);
        outline = (await pdf.getOutline()) ?? [];
        if (outline.length === 0) showOutline = false;
      } catch (err) {
        if (!destroyed) {
          error = errorMessage(err);
          loading = false;
        }
      }
    })();

    return () => {
      destroyed = true;
      flushSave();
      viewer?.setDocument(null as never);
      loadingTask?.destroy();
    };
  });
</script>

<svelte:window onkeydown={onKeydown} />

<div class="reader">
  <header>
    <a class="back" href="/">← Library</a>
    {#if outline.length > 0}
      <button onclick={() => (showOutline = !showOutline)} aria-pressed={showOutline}>Outline</button>
    {/if}
    <h1 title={book?.path}>{book?.title ?? ""}</h1>

    <form class="pager" onsubmit={goToPage}>
      <input
        aria-label="Page number"
        inputmode="numeric"
        bind:value={pageInput}
        onfocus={(e) => e.currentTarget.select()}
        disabled={pageCount === 0}
      />
      <span>/ {pageCount || "–"}</span>
    </form>

    <div class="zoom">
      <button onclick={zoomOut} disabled={pageCount === 0} aria-label="Zoom out">−</button>
      <span class="scale">{Math.round(scale * 100)}%</span>
      <button onclick={zoomIn} disabled={pageCount === 0} aria-label="Zoom in">+</button>
      <button onclick={fitWidth} disabled={pageCount === 0}>Fit width</button>
    </div>

    <button onclick={toggleDicePanel} aria-pressed={dicePanel.open} title="Dice roller (⌘D)">Dice</button>
  </header>

  <div class="body">
    {#if showOutline && outline.length > 0}
      <nav class="outline" aria-label="Outline">
        {@render tree(outline)}
      </nav>
    {/if}

    <main class="stage">
      <div class="viewer-container" bind:this={container}>
        <div class="pdfViewer"></div>
      </div>
      {#if error}
        <div class="overlay error" role="alert">
          <p>Couldn't open this book.</p>
          <p class="detail">{error}</p>
          <a href="/">Back to library</a>
        </div>
      {:else if loading}
        <div class="overlay">Opening…</div>
      {/if}
    </main>
  </div>
</div>

{#snippet tree(nodes: OutlineNode[])}
  <ul>
    {#each nodes as node, i (i)}
      <li>
        <button class="outline-item" onclick={() => goToOutline(node)} disabled={!node.dest}>
          {node.title}
        </button>
        {#if node.items.length > 0}
          {@render tree(node.items)}
        {/if}
      </li>
    {/each}
  </ul>
{/snippet}

<style>
  .reader {
    display: flex;
    flex-direction: column;
    height: 100vh;
  }

  header {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    padding: var(--space-2) var(--space-3);
    background: var(--surface);
    border-bottom: 1px solid var(--border);
  }

  .back {
    color: var(--text-muted);
    text-decoration: none;
    white-space: nowrap;
  }

  .back:hover {
    color: var(--text);
  }

  h1 {
    flex: 1;
    min-width: 0;
    margin: 0;
    font: 600 15px var(--font-title);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .pager,
  .zoom {
    display: flex;
    align-items: center;
    gap: var(--space-1);
    color: var(--text-muted);
    font-variant-numeric: tabular-nums;
  }

  .pager input {
    width: 56px;
    text-align: right;
    padding: var(--space-1) var(--space-2);
  }

  .scale {
    min-width: 48px;
    text-align: center;
  }

  .body {
    flex: 1;
    display: flex;
    min-height: 0;
  }

  .outline {
    width: 260px;
    flex-shrink: 0;
    overflow-y: auto;
    padding: var(--space-2) 0;
    background: var(--surface);
    border-right: 1px solid var(--border);
  }

  .outline ul {
    list-style: none;
    margin: 0;
    padding: 0;
  }

  .outline ul ul {
    padding-left: var(--space-3);
  }

  .outline-item {
    display: block;
    width: 100%;
    text-align: left;
    border: none;
    background: none;
    border-radius: 0;
    padding: var(--space-1) var(--space-3);
    min-height: 0;
    font-size: 13px;
  }

  .outline-item:disabled {
    opacity: 1;
    color: var(--text-muted);
  }

  .stage {
    position: relative;
    flex: 1;
    min-width: 0;
    background: var(--canvas);
  }

  /* PDFViewer refuses to start unless its container is absolutely positioned. */
  .viewer-container {
    position: absolute;
    inset: 0;
    overflow: auto;
  }

  .overlay {
    position: absolute;
    inset: 0;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: var(--space-2);
    color: var(--text-muted);
    background: var(--canvas);
  }

  .overlay p {
    margin: 0;
  }

  .overlay.error p:first-child {
    color: var(--danger);
    font-weight: 500;
  }

  .detail {
    font-size: 12px;
    max-width: 480px;
    text-align: center;
  }

  .overlay a {
    color: var(--accent);
  }
</style>
