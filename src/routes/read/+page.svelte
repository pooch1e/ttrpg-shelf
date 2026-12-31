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
  import { errorMessage, openBook, setLastPage, type Book } from "#lib/api.ts";
  import { loadViewer, openDocument, type OutlineNode } from "#lib/pdf.ts";
  import ReaderToolbar from "#lib/components/ReaderToolbar.svelte";
  import { EmptyState, TreeRow } from "#lib/ui/index.ts";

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

  function goToPage(target: number) {
    if (viewer) viewer.currentPageNumber = target;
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
      scheduleSave(current);
    });
    eventBus.on("scalechanging", ({ scale: next }: { scale: number }) => {
      scale = next;
    });
  }

  onMount(() => {
    let destroyed = false;
    let loadingTask: ReturnType<typeof openDocument> | undefined;

    // The outline arrives after the first fit and narrows the page's space.
    const refit = new ResizeObserver(() => {
      if (viewer?.currentScaleValue === "page-width") fitWidth();
    });
    refit.observe(container);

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
      refit.disconnect();
      flushSave();
      viewer?.setDocument(null as never);
      loadingTask?.destroy();
    };
  });
</script>

<svelte:window onkeydown={onKeydown} />

<div class="reader">
  <ReaderToolbar
    title={book?.title ?? ""}
    path={book?.path}
    page={pageNumber}
    {pageCount}
    {scale}
    outline={outline.length > 0 ? showOutline : undefined}
    ontoggleoutline={() => (showOutline = !showOutline)}
    ongotopage={goToPage}
    onzoomin={zoomIn}
    onzoomout={zoomOut}
    onfitwidth={fitWidth}
  />

  <div class="body">
    {#if showOutline && outline.length > 0}
      <nav class="outline" aria-label="Outline">
        {@render tree(outline, 0)}
      </nav>
    {/if}

    <main class="stage">
      <div class="viewer-container" bind:this={container}>
        <div class="pdfViewer"></div>
      </div>
      {#if error}
        <div class="overlay" role="alert">
          <EmptyState title="Couldn't open this book">
            {error}
            {#snippet action()}<a href="/">Back to library</a>{/snippet}
          </EmptyState>
        </div>
      {:else if loading}
        <div class="overlay">Opening…</div>
      {/if}
    </main>
  </div>
</div>

{#snippet tree(nodes: OutlineNode[], depth: number)}
  <ul>
    {#each nodes as node, i (i)}
      <li>
        <TreeRow label={node.title} {depth} disabled={!node.dest} onselect={() => goToOutline(node)} />
        {#if node.items.length > 0}
          {@render tree(node.items, depth + 1)}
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

  .body {
    display: flex;
    flex: 1;
    min-height: 0;
  }

  .outline {
    flex-shrink: 0;
    width: 250px;
    padding: var(--space-2);
    overflow-y: auto;
    border-right: 1px solid var(--line);
  }

  .outline ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .stage {
    position: relative;
    flex: 1;
    min-width: 0;
    background: var(--bg-canvas);
  }

  /* PDFViewer refuses to start unless its container is absolutely positioned. */
  .viewer-container {
    position: absolute;
    inset: 0;
    overflow: auto;
  }

  .viewer-container :global(.page .canvasWrapper) {
    box-shadow: var(--shadow-page);
  }

  .overlay {
    position: absolute;
    inset: 0;
    display: flex;
    align-items: center;
    justify-content: center;
    background: var(--bg-canvas);
    color: var(--text-2);
  }

  .overlay :global(h2) {
    color: var(--text);
  }
</style>
