<!--
  Reader view — an open book, with its toolbar above and its outline beside it.
-->
<script lang="ts">
  import "pdfjs-dist/web/pdf_viewer.css";
  import { onMount } from "svelte";
  import { page } from "$app/state";
  import ReaderOutline from "#lib/components/ReaderOutline.svelte";
  import ReaderToolbar from "#lib/components/ReaderToolbar.svelte";
  import { createPdfReader } from "#lib/pdf-reader.svelte.ts";
  import { EmptyState } from "#lib/ui/index.ts";

  const reader = createPdfReader(page.url.searchParams.get("id") ?? "");

  let container: HTMLDivElement;
  let isOutlineOpen = $state(true);
  let hasOutline = $derived(reader.outline.length > 0);

  function onkeydown(event: KeyboardEvent) {
    if (!(event.metaKey || event.ctrlKey)) return;
    if (event.key === "=" || event.key === "+") reader.zoomIn();
    else if (event.key === "-") reader.zoomOut();
    else if (event.key === "0") reader.fitWidth();
    else return;
    event.preventDefault();
  }

  onMount(() => reader.open(container));
</script>

<svelte:window {onkeydown} />

<div class="reader">
  <ReaderToolbar
    title={reader.book?.title ?? ""}
    path={reader.book?.path}
    page={reader.pageNumber}
    pageCount={reader.pageCount}
    scale={reader.scale}
    outline={hasOutline ? isOutlineOpen : undefined}
    ontoggleoutline={() => (isOutlineOpen = !isOutlineOpen)}
    ongotopage={reader.goToPage}
    onzoomin={reader.zoomIn}
    onzoomout={reader.zoomOut}
    onfitwidth={reader.fitWidth}
  />

  <div class="body">
    {#if isOutlineOpen && hasOutline}
      <ReaderOutline nodes={reader.outline} onselect={reader.goToOutline} />
    {/if}

    <main class="stage">
      <div class="viewer-container" bind:this={container}>
        <div class="pdfViewer"></div>
      </div>
      {#if reader.error}
        <div class="overlay" role="alert">
          <EmptyState title="Couldn't open this book">
            {reader.error}
            {#snippet action()}<a href="/">Back to library</a>{/snippet}
          </EmptyState>
        </div>
      {:else if reader.isLoading}
        <div class="overlay">Opening…</div>
      {/if}
    </main>
  </div>
</div>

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
