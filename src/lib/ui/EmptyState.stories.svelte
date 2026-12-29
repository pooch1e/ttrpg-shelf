<!--
  Stories for EmptyState.
-->
<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import FolderPlus from "@lucide/svelte/icons/folder-plus";
  import Button from "./Button.svelte";
  import EmptyState from "./EmptyState.svelte";

  const { Story } = defineMeta({
    title: "Components/EmptyState",
    component: EmptyState,
  });
</script>

<Story name="Empty shelf">
  {#snippet template()}
    <EmptyState title="Your shelf is empty">
      Add a folder of PDFs to get started. Files stay where they are and are never changed.
      {#snippet action()}<Button variant="primary" icon={FolderPlus}>Add folder</Button>{/snippet}
    </EmptyState>
  {/snippet}
</Story>
<Story name="No matches">
  {#snippet template()}<EmptyState>No books match these filters.</EmptyState>{/snippet}
</Story>
