<!--
  ReaderToolbar — the bar above an open book: back to the library, the outline
  toggle, a page box and zoom. It leaves room for the buttons in the corner.
-->
<script lang="ts">
  import ArrowLeft from "@lucide/svelte/icons/arrow-left";
  import Minus from "@lucide/svelte/icons/minus";
  import MoveHorizontal from "@lucide/svelte/icons/move-horizontal";
  import PanelLeft from "@lucide/svelte/icons/panel-left";
  import Plus from "@lucide/svelte/icons/plus";
  import { IconButton, TextField } from "#lib/ui/index.ts";

  interface Props {
    title: string;
    path?: string;
    page: number;
    /** Zero until the book has loaded, which disables the page and zoom controls. */
    pageCount: number;
    scale: number;
    /** Whether the outline is showing. Leave out for a book without one. */
    outline?: boolean;
    ontoggleoutline: () => void;
    /** Only called with a page that exists. */
    ongotopage: (page: number) => void;
    onzoomin: () => void;
    onzoomout: () => void;
    onfitwidth: () => void;
  }

  let {
    title,
    path,
    page,
    pageCount,
    scale,
    outline,
    ontoggleoutline,
    ongotopage,
    onzoomin,
    onzoomout,
    onfitwidth,
  }: Props = $props();

  // Follows the page while scrolling, and can be typed over in between.
  let draft = $derived(String(page));
  let loading = $derived(pageCount === 0);

  /**
   * The page box selects its number when focused, so typing replaces it. A click
   * would then place the cursor and undo that, so the first one only focuses.
   */
  function focusWithoutCursor(event: MouseEvent & { currentTarget: HTMLInputElement }) {
    if (document.activeElement === event.currentTarget) return;
    event.preventDefault();
    event.currentTarget.focus();
  }

  function submit(event: SubmitEvent) {
    event.preventDefault();
    const target = Number.parseInt(draft, 10);
    if (target >= 1 && target <= pageCount) ongotopage(target);
    else draft = String(page);
  }
</script>

<header>
  <a href="/" class="back" aria-label="Back to library" title="Back to library">
    <ArrowLeft size={16} aria-hidden="true" />
  </a>
  {#if outline !== undefined}
    <IconButton icon={PanelLeft} label="Outline" aria-pressed={outline} onclick={ontoggleoutline} />
  {/if}
  <div class="title">
    {#if title}<h1 title={path}>{title}</h1>{/if}
  </div>

  <form onsubmit={submit}>
    <TextField
      label="Page number"
      inputmode="numeric"
      bind:value={draft}
      onfocus={(event) => event.currentTarget.select()}
      onmousedown={focusWithoutCursor}
      disabled={loading}
    />
    <span>of {pageCount || "–"}</span>
  </form>

  <span class="divider"></span>
  <IconButton icon={Minus} label="Zoom out" title="Zoom out (⌘−)" onclick={onzoomout} disabled={loading} />
  <span class="scale">{Math.round(scale * 100)}%</span>
  <IconButton icon={Plus} label="Zoom in" title="Zoom in (⌘+)" onclick={onzoomin} disabled={loading} />
  <IconButton icon={MoveHorizontal} label="Fit width" title="Fit width (⌘0)" onclick={onfitwidth} disabled={loading} />
</header>

<style>
  header {
    display: flex;
    flex: none;
    align-items: center;
    gap: var(--space-1);
    height: var(--bar-height);
    padding: 0 max(var(--space-3), var(--corner-width, 0px)) 0 var(--space-3);
    border-bottom: 1px solid var(--line);
    color: var(--text-2);
    font-variant-numeric: tabular-nums;
  }

  .back {
    display: grid;
    flex: none;
    place-items: center;
    width: var(--icon-button-width);
    height: var(--icon-button-height);
    border-radius: var(--radius-m);
    color: var(--text-2);
  }

  .back:hover {
    background: var(--hover);
    color: var(--text);
  }

  .title {
    flex: 1;
    min-width: 0;
    padding: 0 var(--space-2);
  }

  h1 {
    margin: 0;
    overflow: hidden;
    color: var(--text);
    font-size: var(--fs-small);
    font-weight: 400;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  form {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    white-space: nowrap;
  }

  form > :global(:first-child) {
    width: 57px;
    text-align: right;
  }

  .scale {
    min-width: 40px;
    text-align: center;
  }

  .divider {
    flex: none;
    width: 1px;
    height: 16px;
    margin: 0 var(--space-1);
    background: var(--line-strong);
  }
</style>
