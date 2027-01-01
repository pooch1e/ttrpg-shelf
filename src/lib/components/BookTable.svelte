<!--
  BookTable — the library's list of books, with a checkbox column and
  highlighted selected rows. Clicking a row selects it; its title, or a
  double-click, opens it. The parent owns the selection.
-->
<script lang="ts">
  import type { Book } from "#lib/api.ts";
  import { formatDate, formatSize } from "#lib/format.ts";
  import { Badge, Checkbox, Tag } from "#lib/ui/index.ts";

  interface Props {
    books: Book[];
    selected: ReadonlySet<string>;
    /** A click anywhere on the row; the event carries ⌘ and Shift. */
    onrowclick: (event: MouseEvent, index: number) => void;
    ontoggle: (index: number) => void;
    ontoggleall: () => void;
    onopen: (book: Book) => void;
  }

  let { books, selected, onrowclick, ontoggle, ontoggleall, onopen }: Props = $props();

  let count = $derived(books.filter((b) => selected.has(b.id)).length);
</script>

<table>
  <thead>
    <tr>
      <th class="check">
        <Checkbox
          label="Select all"
          checked={count > 0 && count === books.length}
          indeterminate={count > 0 && count < books.length}
          onchange={ontoggleall}
        />
      </th>
      <th>Title</th>
      <th class="num">Size</th>
      <th class="date">Added</th>
      <th class="date">Last opened</th>
    </tr>
  </thead>
  <tbody>
    {#each books as book, index (book.id)}
      <tr
        class:selected={selected.has(book.id)}
        class:missing={book.missing}
        onclick={(e) => onrowclick(e, index)}
        ondblclick={() => onopen(book)}
      >
        <td class="check">
          <Checkbox
            label={`Select ${book.title}`}
            checked={selected.has(book.id)}
            onclick={(e) => e.stopPropagation()}
            onchange={() => ontoggle(index)}
          />
        </td>
        <td>
          <div class="title">
            {#if book.missing}
              <span class="name" title={book.path}>{book.title}</span>
              <Badge>Missing</Badge>
            {:else}
              <a
                class="name"
                href={`/read?id=${encodeURIComponent(book.id)}`}
                title={book.path}
                onclick={(e) => e.stopPropagation()}>{book.title}</a
              >
            {/if}
            {#if book.lastPage}<span class="page">p. {book.lastPage}</span>{/if}
            {#each book.tags as tag (tag.id)}
              <Tag name={tag.name} size="small" />
            {/each}
          </div>
        </td>
        <td class="num">{formatSize(book.size)}</td>
        <td class="date">{formatDate(book.addedAt)}</td>
        <td class="date">{formatDate(book.lastOpenedAt)}</td>
      </tr>
    {/each}
  </tbody>
</table>

<style>
  table {
    width: 100%;
    border-collapse: collapse;
    table-layout: fixed;
  }

  th,
  td {
    height: var(--table-row-height);
    padding: 0 var(--space-2);
    overflow: hidden;
    border-bottom: 1px solid var(--line);
    font-weight: 400;
    text-align: left;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  th {
    border-top: 1px solid var(--line);
    color: var(--text-2);
  }

  :is(th, td):nth-child(n + 3) {
    border-left: 1px solid var(--line);
  }

  .check {
    width: 32px;
    overflow: visible;
  }

  .num {
    width: 84px;
    text-align: right;
    font-variant-numeric: tabular-nums;
  }

  .date {
    width: 112px;
  }

  td.date {
    color: var(--text-2);
  }

  tbody tr {
    cursor: default;
    user-select: none;
  }

  tbody tr:hover {
    background: var(--hover);
  }

  tbody tr.selected {
    background: var(--row-selected);
  }

  .title {
    display: flex;
    align-items: center;
    gap: 6px;
    height: 100%;
  }

  .name {
    min-width: 60px;
    overflow: hidden;
    border-radius: 3px;
    color: inherit;
    font-weight: 500;
    text-decoration: none;
    text-overflow: ellipsis;
  }

  a.name:hover {
    text-decoration: underline;
  }

  a.name:focus-visible {
    box-shadow: var(--focus-ring-inset);
  }

  .missing .name {
    color: var(--text-2);
    font-weight: 400;
  }

  .page {
    flex: none;
    color: var(--text-2);
    font-size: var(--fs-smaller);
    font-variant-numeric: tabular-nums;
  }

  @container (max-width: 400px) {
    .page,
    .title :global(.tag) {
      display: none;
    }
  }

  @container (max-width: 600px) {
    .date {
      display: none;
    }
  }
</style>
