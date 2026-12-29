<!--
  Stories for Tag.
-->
<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import { TAG_COLOURS } from "$lib/tag-colour";
  import Tag from "./Tag.svelte";

  const { Story } = defineMeta({
    title: "Components/Tag",
    component: Tag,
    args: { name: "horror" },
  });
</script>

<Story name="Default" />
<Story name="Removable" args={{ onremove: () => {} }} />
<Story name="On some of the selection" args={{ partial: true, detail: "2/5", onremove: () => {} }} />
<Story name="Collection" args={{ name: "Nine Lanterns / Adventures", plain: true, onremove: () => {} }} />
<Story name="Small" args={{ size: "small" }} />
<Story name="Every colour" asChild>
  <div style="display: flex; flex-wrap: wrap; gap: 6px">
    {#each TAG_COLOURS as colour (colour)}<Tag name={colour} {colour} />{/each}
  </div>
</Story>
