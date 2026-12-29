<!--
  Stories for Sidebar.
-->
<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import { buildTree } from "$lib/collections";
  import { books, collections, tags } from "../../stories/fixtures";
  import Sidebar from "./Sidebar.svelte";

  const { Story } = defineMeta({
    title: "Screens/Sidebar",
    component: Sidebar,
    args: {
      view: { kind: "collection", id: 2 },
      tree: buildTree(collections),
      tags,
      selectedTags: [4, 5],
      tagMode: "any",
      totalBooks: books.length,
      missingCount: 1,
      onview: () => {},
      ontoggletag: () => {},
      ontagmode: () => {},
      oncreatecollection: () => {},
      onrenamecollection: () => {},
      ondeletecollection: () => {},
      onrenametag: () => {},
      ondeletetag: () => {},
    },
  });
</script>

<Story name="Default">
  {#snippet template(args)}<div style="width: 250px"><Sidebar {...args} /></div>{/snippet}
</Story>
<Story name="Nothing organised yet" args={{ view: { kind: "all" }, tree: [], tags: [], selectedTags: [], missingCount: 0 }}>
  {#snippet template(args)}<div style="width: 250px"><Sidebar {...args} /></div>{/snippet}
</Story>
