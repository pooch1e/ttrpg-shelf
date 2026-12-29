<!--
  Stories for TreeRow.
-->
<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import Pencil from "@lucide/svelte/icons/pencil";
  import X from "@lucide/svelte/icons/x";
  import IconButton from "./IconButton.svelte";
  import TreeRow from "./TreeRow.svelte";

  const { Story } = defineMeta({
    title: "Components/TreeRow",
    component: TreeRow,
    args: { label: "Nine Lanterns", count: 6, onselect: () => {} },
    argTypes: { tools: { control: false } },
  });

  let expanded = $state(true);
</script>

<Story name="Default" />
<Story name="Current" args={{ current: true }} />
<Story name="Filter that is on" args={{ label: "#horror", count: 3, pressed: true }} />
<Story name="With nested rows" asChild>
  <TreeRow label="Nine Lanterns" count={6} {expanded} ontoggle={() => (expanded = !expanded)} onselect={() => {}} />
  {#if expanded}
    <TreeRow label="Adventures" count={3} depth={1} onselect={() => {}} />
    <TreeRow label="Supplements" count={2} depth={1} onselect={() => {}} />
  {/if}
</Story>
<Story name="With tools on hover" asChild>
  <TreeRow label="Hollow Star" count={2} onselect={() => {}}>
    {#snippet tools()}
      <IconButton icon={Pencil} size="small" label="Rename Hollow Star" />
      <IconButton icon={X} size="small" label="Delete Hollow Star" />
    {/snippet}
  </TreeRow>
</Story>
