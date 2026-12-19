<!--
  Inspector — edits the selected books: shows their tags and collections,
  adds or removes either for every selected book at once, and offers to
  forget books whose files are missing.
-->
<script lang="ts">
  import type { Book, Collection, Tag } from "$lib/api";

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

  function pickCollection(event: Event) {
    const select = event.currentTarget as HTMLSelectElement;
    const id = Number(select.value);
    select.value = "";
    if (id) onaddcollection(id);
  }

  const partial = (count: number) => (books.length > 1 && count < books.length ? ` (${count}/${books.length})` : "");
</script>

<aside class="inspector" aria-label="Selected books">
  <header>
    <h2>{single ? single.title : `${books.length} books selected`}</h2>
    <button class="close" aria-label="Clear selection" onclick={onclose}>×</button>
  </header>

  {#if single}
    <p class="path" title={single.path}>{single.path}</p>
  {/if}

  {#if allMissing}
    <section class="missing">
      <p>
        {single ? "This file" : "These files"} can't be found. {single ? "It" : "They"} will reappear with tags and
        collections intact if the file comes back on a rescan.
      </p>
      <button class="danger" onclick={onforget}>Forget {single ? "book" : `${books.length} books`}…</button>
    </section>
  {/if}

  <section>
    <h3>Tags</h3>
    {#if tagCounts.length > 0}
      <ul class="chips">
        {#each tagCounts as [id, { name, count }] (id)}
          <li class="chip" class:partial={count < books.length}>
            #{name}{partial(count)}
            <button aria-label={`Remove tag ${name}`} onclick={() => onremovetag(id)}>×</button>
          </li>
        {/each}
      </ul>
    {/if}
    <form onsubmit={submitTag}>
      <input
        placeholder={books.length > 1 ? "Add a tag to all" : "Add a tag"}
        aria-label="Add a tag"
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
    <h3>Collections</h3>
    {#if collectionCounts.length > 0}
      <ul class="chips stacked">
        {#each collectionCounts as entry (entry.id)}
          <li class="chip" class:partial={entry.count < books.length}>
            <span class="chip-text">{entry.path}{partial(entry.count)}</span>
            <button aria-label={`Remove from ${entry.path}`} onclick={() => onremovecollection(entry.id)}>×</button>
          </li>
        {/each}
      </ul>
    {/if}
    {#if addableCollections.length > 0}
      <select aria-label="Add to collection" onchange={pickCollection}>
        <option value="">Add to collection…</option>
        {#each addableCollections as c (c.id)}
          <option value={c.id}>{c.path}</option>
        {/each}
      </select>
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
    padding: var(--space-4);
    overflow-y: auto;
    background: var(--surface);
    border-left: 1px solid var(--border);
  }

  header {
    display: flex;
    align-items: flex-start;
    gap: var(--space-2);
  }

  h2 {
    flex: 1;
    margin: 0;
    font: 600 16px/1.3 var(--font-title);
    overflow-wrap: anywhere;
  }

  h3 {
    margin: 0 0 var(--space-2);
    font-size: 11px;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    color: var(--text-muted);
  }

  .close {
    border: none;
    background: none;
    padding: 0 var(--space-1);
    min-height: 0;
    font-size: 18px;
    line-height: 1;
    color: var(--text-muted);
  }

  .path {
    margin: calc(-1 * var(--space-3)) 0 0;
    font-size: 12px;
    color: var(--text-muted);
    overflow-wrap: anywhere;
  }

  section {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }

  section h3 {
    margin: 0;
  }

  .chips {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-1);
  }

  .chips.stacked {
    flex-direction: column;
    align-items: stretch;
  }

  .chip {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
    padding: 1px 2px 1px var(--space-2);
    font-size: 12px;
    background: var(--surface-2);
    border: 1px solid var(--border);
    border-radius: 999px;
  }

  .stacked .chip {
    border-radius: var(--radius);
  }

  .chip.partial {
    border-style: dashed;
    color: var(--text-muted);
  }

  .chip-text {
    flex: 1;
    min-width: 0;
    overflow-wrap: anywhere;
  }

  .chip button {
    border: none;
    background: none;
    padding: 0 4px;
    min-height: 18px;
    color: var(--text-muted);
    border-radius: 999px;
  }

  .chip button:hover {
    color: var(--danger);
  }

  form input,
  select {
    width: 100%;
  }

  .missing p {
    margin: 0;
    font-size: 13px;
    color: var(--text-muted);
  }

  .danger {
    align-self: flex-start;
    color: var(--danger);
    border-color: color-mix(in srgb, var(--danger) 40%, var(--border));
  }

  .hint {
    margin: 0;
    font-size: 12px;
    color: var(--text-muted);
  }
</style>
