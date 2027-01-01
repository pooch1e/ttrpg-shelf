<!--
  SelectedBookTags — the tags on the selected books, where one can be added to
  or removed from all of them at once.
-->
<script lang="ts">
  import type { Book, Tag as BookTag } from "#lib/api.ts";
  import { countTags } from "#lib/book-labels.ts";
  import { SectionHeading, Tag, TextField } from "#lib/ui/index.ts";

  interface Props {
    books: Book[];
    /** Every tag in the library, to suggest while typing. */
    tags: BookTag[];
    onadd: (name: string) => void;
    onremove: (id: number) => void;
  }

  let { books, tags, onadd, onremove }: Props = $props();

  let newTag = $state("");
  let tagCounts = $derived(countTags(books));

  function submit(event: SubmitEvent) {
    event.preventDefault();
    const name = newTag.trim();
    if (!name) return;
    onadd(name);
    newTag = "";
  }
</script>

<SectionHeading>Tags</SectionHeading>
{#if tagCounts.length > 0}
  <ul class="chips">
    {#each tagCounts as { id, name, count } (id)}
      {@const isPartial = count < books.length}
      <li>
        <Tag
          {name}
          partial={isPartial}
          detail={isPartial ? `${count}/${books.length}` : undefined}
          removeLabel={`Remove tag ${name}`}
          onremove={() => onremove(id)}
        />
      </li>
    {/each}
  </ul>
{/if}
<form onsubmit={submit}>
  <TextField
    label="Add a tag"
    placeholder={books.length > 1 ? "Add a tag to all" : "Add a tag"}
    list="tag-suggestions"
    bind:value={newTag}
  />
  <datalist id="tag-suggestions">
    {#each tags as tag (tag.id)}
      <option value={tag.name}></option>
    {/each}
  </datalist>
</form>
