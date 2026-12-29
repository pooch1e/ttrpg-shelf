<!--
  Stories for InlineEdit.
-->
<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import InlineEdit from "./InlineEdit.svelte";

  const { Story } = defineMeta({
    title: "Components/InlineEdit",
    component: InlineEdit,
    args: { label: "Collection name", value: "Hollow Star", oncommit: () => {}, oncancel: () => {} },
    // It takes focus on mount, which would scroll a page showing every story.
    tags: ["!autodocs"],
  });
</script>

<Story name="Rename" />
<Story name="New, nested" args={{ label: "New collection name", value: "", depth: 1 }} />
