<!--
  LibraryToolbar — narrows down and sorts the list of books, and says how many
  there are.
-->
<script lang="ts">
  import Search from "@lucide/svelte/icons/search";
  import type { SortKey } from "#lib/api.ts";
  import { SORT_OPTIONS } from "#lib/library-sort.ts";
  import { Button, Select, TextField } from "#lib/ui/index.ts";

  interface Props {
    text: string;
    sort: SortKey;
    /** Whether tags or text are hiding books, and can be cleared. */
    isFiltering: boolean;
    /** How many books are listed, or what's happening instead. */
    status: string;
    ontext: (text: string) => void;
    onsort: (sort: SortKey) => void;
    onclear: () => void;
  }

  let { text, sort, isFiltering, status, ontext, onsort, onclear }: Props = $props();
</script>

<div class="toolbar">
  <div class="search">
    <TextField
      type="search"
      shape="search"
      icon={Search}
      label="Filter by title"
      placeholder="Filter by title"
      bind:value={() => text, ontext}
    />
  </div>
  <Select quiet label="Sort by" options={SORT_OPTIONS} bind:value={() => sort, onsort} />
  {#if isFiltering}
    <Button variant="ghost" onclick={onclear}>Clear filters</Button>
  {/if}
  <span class="count">{status}</span>
</div>

<style>
  .toolbar {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
  }

  .search {
    flex: 1 1 140px;
    max-width: 280px;
  }

  .count {
    margin-left: auto;
    color: var(--text-2);
    font-size: var(--fs-smaller);
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }
</style>
