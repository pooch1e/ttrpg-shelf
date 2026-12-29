<!--
  Stories for SectionHeading.
-->
<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import Plus from "@lucide/svelte/icons/plus";
  import IconButton from "./IconButton.svelte";
  import SectionHeading from "./SectionHeading.svelte";

  const { Story } = defineMeta({
    title: "Components/SectionHeading",
    component: SectionHeading,
  });
</script>

<Story name="Default">
  {#snippet template()}<SectionHeading>Tags</SectionHeading>{/snippet}
</Story>
<Story name="With an action">
  {#snippet template()}
    <SectionHeading>
      Collections
      {#snippet action()}<IconButton icon={Plus} size="small" label="New collection" />{/snippet}
    </SectionHeading>
  {/snippet}
</Story>
