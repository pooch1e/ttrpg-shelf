<!--
  Stories for ReaderToolbar.
-->
<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import ReaderToolbar from "./ReaderToolbar.svelte";

  const { Story } = defineMeta({
    title: "Screens/ReaderToolbar",
    component: ReaderToolbar,
    args: {
      title: "The Drowned Archive",
      page: 30,
      pageCount: 64,
      scale: 1.1,
      outline: true,
      ontoggleoutline: () => {},
      ongotopage: () => {},
      onzoomin: () => {},
      onzoomout: () => {},
      onfitwidth: () => {},
    },
  });
</script>

<Story name="Default" />
<Story name="Still loading" args={{ title: "", page: 1, pageCount: 0, scale: 1, outline: undefined }} />
