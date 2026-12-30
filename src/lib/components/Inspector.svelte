<!--
  Inspector — edits the selected books: shows their tags and collections,
  adds or removes either for every selected book at once, and offers to
  forget books whose files are missing.
-->
<script lang="ts">
  import X from "@lucide/svelte/icons/x";
  import type { Book, Collection, Tag as BookTag } from "#lib/api.ts";
  import { Button, Callout, IconButton, SectionHeading, Select, Tag, TextField } from "#lib/ui/index.ts";

  interface Props {
    books: Book[];
    tags: BookTag[];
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

  let tagDraft = $state("");

  /** Each label with how many of the selected books carry it. */
  let tagCounts = $derived.by(() => {
    const counts = new Map<number, { name: string; count: number }>();
    for (const book of books) {
      for (const tag of book.tags) {
        const entry = counts.get(tag.id) ?? { name: tag.name, count: 0 };
        entry.count++;
        counts.set(tag.id, entry);
      }
    }
    return [...counts].sort(([, a], [, b]) => a.name.localeCompare(b.name));
  });

  let collectionCounts = $derived.by(() => {
    const counts = new Map<number, number>();
    for (const book of books) {
      for (const id of book.collectionIds) counts.set(id, (counts.get(id) ?? 0) + 1);
    }
    return [...counts]
      .map(([id, count]) => ({ id, count, path: paths.get(id) ?? "?" }))
      .sort((a, b) => a.path.localeCompare(b.path));
  });

  let addableCollections = $derived(
    collections
      .filter((c) => collectionCounts.find((x) => x.id === c.id)?.count !== books.length)
      .map((c) => ({ id: c.id, path: paths.get(c.id) ?? c.name }))
      .sort((a, b) => a.path.localeCompare(b.path)),
  );

  let allMissing = $derived(books.length > 0 && books.every((b) => b.missing));
  let single = $derived(books.length === 1 ? books[0] : null);

  function submitTag(event: SubmitEvent) {
    event.preventDefault();
    const name = tagDraft.trim();
    if (!name) return;
    onaddtag(name);
    tagDraft = "";
  }

  let picked = $state("");

  function pickCollection() {
    const id = Number(picked);
    picked = "";
    if (id) onaddcollection(id);
  }

  const share = (count: number) => (count < books.length ? `${count}/${books.length}` : undefined);
</script>

<aside class="inspector" aria-label="Selected books">
  <header>
    <div class="title">
      <h2>{single ? single.title : `${books.length} books selected`}</h2>
      {#if single}<p class="path" title={single.path}>{single.path}</p>{/if}
    </div>
    <IconButton icon={X} size="small" label="Clear selection" onclick={onclose} />
  </header>

  {#if allMissing}
    <section>
      <Callout>
        {single ? "This file" : "These files"} can't be found. {single ? "It" : "They"} will reappear with tags and collections
        intact if the file comes back on a rescan.
      </Callout>
      <Button variant="danger" onclick={onforget}>Forget {single ? "book" : `${books.length} books`}…</Button>
    </section>
  {/if}

  <section>
    <SectionHeading>Tags</SectionHeading>
    {#if tagCounts.length > 0}
      <ul class="chips">
        {#each tagCounts as [id, { name, count }] (id)}
          <li>
            <Tag
              {name}
              partial={count < books.length}
              detail={share(count)}
              removeLabel={`Remove tag ${name}`}
              onremove={() => onremovetag(id)}
            />
          </li>
        {/each}
      </ul>
    {/if}
    <form onsubmit={submitTag}>
      <TextField
        label="Add a tag"
        placeholder={books.length > 1 ? "Add a tag to all" : "Add a tag"}
        list="tag-suggestions"
        bind:value={tagDraft}
      />
      <datalist id="tag-suggestions">
        {#each tags as tag (tag.id)}
          <option value={tag.name}></option>
        {/each}
      </datalist>
    </form>
  </section>

  <section>
    <SectionHeading>Collections</SectionHeading>
    {#if collectionCounts.length > 0}
      <ul class="chips">
        {#each collectionCounts as entry (entry.id)}
          <li>
            <Tag
              plain
              name={entry.path}
              partial={entry.count < books.length}
              detail={share(entry.count)}
              removeLabel={`Remove from ${entry.path}`}
              onremove={() => onremovecollection(entry.id)}
            />
          </li>
        {/each}
      </ul>
    {/if}
    {#if addableCollections.length > 0}
      <Select
        label="Add to collection"
        options={[
          { value: "", label: "Add to collection…" },
          ...addableCollections.map((c) => ({ value: String(c.id), label: c.path })),
        ]}
        bind:value={picked}
        onchange={pickCollection}
      />
    {:else if collections.length === 0}
      <p class="hint">Create a collection in the sidebar first.</p>
    {/if}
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
  .hint {
    margin: var(--space-1) 0 0;
    color: var(--text-2);
    font-size: var(--fs-smaller);
  }

  section {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }

  .chips {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .chips li {
    display: flex;
    max-width: 100%;
  }
</style>
