<!--
  Stories for FolderList.
-->
<script module lang="ts">
  import { defineMeta } from "@storybook/sveltekit";
  import FolderList from "./FolderList.svelte";

  const { Story } = defineMeta({
    title: "Screens/FolderList",
    component: FolderList,
    args: {
      roots: [
        { id: 1, path: "/Volumes/Books" },
        { id: 2, path: "/Users/priya/Documents/RPGs" },
      ],
      isScanning: false,
      onremove: () => {},
    },
  });
</script>

<Story name="Default" />
<Story name="While scanning" args={{ isScanning: true }} />
<Story
  name="Worst case"
  args={{
    roots: [
      { id: 1, path: "/" },
      { id: 2, path: "/Users/aleksandra/Library/Mobile Documents/Role-playing games/Scans/The Ninety-Nine Lanterns (2nd)" },
      { id: 3, path: "/Users/aleksandra/Documents/ספרים/كتب/משחקים" },
    ],
  }}
>
  {#snippet template(args)}<div style="width: 320px"><FolderList {...args} /></div>{/snippet}
</Story>
