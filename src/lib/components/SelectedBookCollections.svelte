<!--
  SelectedBookCollections — the collections the selected books are in, where
  all of them can be added to one or removed from it at once.
-->
<script lang="ts">
  import type { Book, Collection } from "#lib/api.ts";
  import { collectionsToOffer, countCollections } from "#lib/book-labels.ts";
  import { SectionHeading, Select, Tag } from "#lib/ui/index.ts";

  interface Props {
    books: Book[];
    /** Every collection in the library. */
    collections: Collection[];
    /** Each collection's path by its id. */
    paths: Map<number, string>;
    onadd: (id: number) => void;
    onremove: (id: number) => void;
  }

  let { books, collections, paths, onadd, onremove }: Props = $props();

  let chosenValue = $state("");
  let collectionCounts = $derived(countCollections(books, paths));
  let choices = $derived(collectionsToOffer(books, collections, paths));

  function addToChosen() {
    const id = Number(chosenValue);
    chosenValue = "";
    if (id) onadd(id);
  }
</script>

<SectionHeading>Collections</SectionHeading>
{#if collectionCounts.length > 0}
  <ul class="chips">
    {#each collectionCounts as { id, path, count } (id)}
      {@const isPartial = count < books.length}
      <li>
        <Tag
          plain
          name={path}
          partial={isPartial}
          detail={isPartial ? `${count}/${books.length}` : undefined}
          removeLabel={`Remove from ${path}`}
          onremove={() => onremove(id)}
        />
      </li>
    {/each}
  </ul>
{/if}
{#if choices.length > 0}
  <Select
    label="Add to collection"
    options={[
      { value: "", label: "Add to collection…" },
      ...choices.map(({ id, path }) => ({ value: String(id), label: path })),
    ]}
    bind:value={chosenValue}
    onchange={addToChosen}
  />
{:else if collections.length === 0}
  <p class="hint">Create a collection in the sidebar first.</p>
{/if}
