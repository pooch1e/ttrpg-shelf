<!--
  Stories for BookTable.
-->
<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import { books, missingBook } from "../../stories/fixtures";
  import BookTable from "./BookTable.svelte";

  const { Story } = defineMeta({
    title: "Screens/BookTable",
    component: BookTable,
    args: {
      books: [...books, missingBook],
      selected: new Set(["book-3", "book-4"]),
      onrowclick: () => {},
      ontoggle: () => {},
      ontoggleall: () => {},
      onopen: () => {},
    },
  });
</script>

<Story name="Two selected" />
<Story name="Nothing selected" args={{ selected: new Set() }} />
