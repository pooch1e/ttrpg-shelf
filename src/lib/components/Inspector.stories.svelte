<!--
  Stories for Inspector.
-->
<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import { collectionPaths } from "$lib/collections";
  import { books, collections, missingBook, tags } from "../../stories/fixtures";
  import Inspector from "./Inspector.svelte";

  const { Story } = defineMeta({
    title: "Screens/Inspector",
    component: Inspector,
    args: {
      books: [books[2]],
      tags,
      collections,
      paths: collectionPaths(collections),
      onaddtag: () => {},
      onremovetag: () => {},
      onaddcollection: () => {},
      onremovecollection: () => {},
      onforget: () => {},
      onclose: () => {},
    },
    // Each copy holds the same suggestion-list id, so show one at a time.
    tags: ["!autodocs"],
  });
</script>

<Story name="One book">
  {#snippet template(args)}<div style="width: 290px"><Inspector {...args} /></div>{/snippet}
</Story>
<Story name="Several books" args={{ books: books.slice(1, 4) }}>
  {#snippet template(args)}<div style="width: 290px"><Inspector {...args} /></div>{/snippet}
</Story>
<Story name="Missing book" args={{ books: [missingBook] }}>
  {#snippet template(args)}<div style="width: 290px"><Inspector {...args} /></div>{/snippet}
</Story>
