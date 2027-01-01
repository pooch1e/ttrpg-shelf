<!--
  NoBooks — says why the list of books is empty, and what to do about it.
-->
<script lang="ts">
  import type { LibraryView } from "#lib/library-view.ts";
  import { EmptyState } from "#lib/ui/index.ts";

  interface Props {
    view: LibraryView;
    isFiltering: boolean;
    isScanning: boolean;
  }

  let { view, isFiltering, isScanning }: Props = $props();
</script>

<EmptyState>
  {#if isScanning}
    Scanning your folders…
  {:else if isFiltering}
    No books match these filters.
  {:else if view.kind === "collection"}
    This collection is empty. Select books and add them from the panel on the right.
  {:else}
    No PDFs found in your folders yet.
  {/if}
</EmptyState>
