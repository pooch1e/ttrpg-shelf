<!--
  Inspector — the panel for the selected books: what they are, their tags and
  collections, and a way to forget books whose files are missing.
-->
<script lang="ts">
  import X from "@lucide/svelte/icons/x";
  import type { Book, Collection, Tag } from "#lib/api.ts";
  import SelectedBookCollections from "#lib/components/SelectedBookCollections.svelte";
  import SelectedBookTags from "#lib/components/SelectedBookTags.svelte";
  import { Button, Callout, IconButton } from "#lib/ui/index.ts";

  interface Props {
    books: Book[];
    tags: Tag[];
    collections: Collection[];
    paths: Map<number, string>;
    onaddtag: (name: string) => void;
    onremovetag: (tagId: number) => void;
    onaddcollection: (id: number) => void;
    onremovecollection: (id: number) => void;
    onforget: () => void;
    onclose: () => void;
  }

  let {
    books,
    tags,
    collections,
    paths,
    onaddtag,
    onremovetag,
    onaddcollection,
    onremovecollection,
    onforget,
    onclose,
  }: Props = $props();

  let areAllMissing = $derived(books.length > 0 && books.every((book) => book.missing));
  let onlyBook = $derived(books.length === 1 ? books[0] : null);
</script>

<aside class="inspector" aria-label="Selected books">
  <header>
    <div class="title">
      <h2>{onlyBook ? onlyBook.title : `${books.length} books selected`}</h2>
      {#if onlyBook}<p class="path" title={onlyBook.path}>{onlyBook.path}</p>{/if}
    </div>
    <IconButton icon={X} size="small" label="Clear selection" onclick={onclose} />
  </header>

  {#if areAllMissing}
    <section>
      <Callout>
        {onlyBook ? "This file" : "These files"} can't be found. {onlyBook ? "It" : "They"} will reappear with tags and collections
        intact if the file comes back on a rescan.
      </Callout>
      <Button variant="danger" onclick={onforget}>Forget {onlyBook ? "book" : `${books.length} books`}…</Button>
    </section>
  {/if}

  <section><SelectedBookTags {books} {tags} onadd={onaddtag} onremove={onremovetag} /></section>

  <section>
    <SelectedBookCollections
      {books}
      {collections}
      {paths}
      onadd={onaddcollection}
      onremove={onremovecollection}
    />
  </section>
</aside>

<style>
  .inspector {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
    padding: max(0px, var(--space-4) - var(--corner-height, 0px)) var(--space-4) var(--space-4);
    overflow-y: auto;
    /* A border stays put while the panel scrolls, which keeps the window's corner buttons clear. */
    border-top: var(--corner-height, 0px) solid var(--bg-side);
    box-shadow: -1px 0 0 var(--line);
    background: var(--bg-side);
  }

  header {
    display: flex;
    align-items: flex-start;
    gap: var(--space-2);
  }

  .title {
    flex: 1;
    min-width: 0;
    overflow-wrap: anywhere;
  }

  h2 {
    margin: 0;
    font-family: var(--font-title);
    font-size: var(--fs-medium);
    font-weight: 600;
  }

  .path,
  section > :global(.hint) {
    margin: var(--space-1) 0 0;
    color: var(--text-2);
    font-size: var(--fs-smaller);
  }

  section {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }

  section > :global(.chips) {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  section > :global(.chips > li) {
    display: flex;
    max-width: 100%;
  }
</style>
