<!--
  Stories for ListRow.
-->
<script module lang="ts">
  import { defineMeta } from "@storybook/sveltekit";
  import ListRow from "./ListRow.svelte";

  const { Story } = defineMeta({
    title: "Components/ListRow",
    component: ListRow,
    args: { title: "Vault door", detail: "Three locks, one key.", fact: "Session 3", onopen: () => {} },
  });
</script>

<Story name="With a fact">
  {#snippet template(args)}<ul style="width: 268px; padding: 0"><ListRow {...args} /></ul>{/snippet}
</Story>
<Story name="Title and detail" args={{ fact: undefined }}>
  {#snippet template(args)}<ul style="width: 268px; padding: 0"><ListRow {...args} /></ul>{/snippet}
</Story>
<Story
  name="Long text"
  args={{ title: "Aleksandra Wiśniewska-Kowalczyk, Keeper of Lanterns", detail: "https://example.com/handouts/vault-door-v12-final.pdf" }}
>
  {#snippet template(args)}<ul style="width: 268px; padding: 0"><ListRow {...args} /></ul>{/snippet}
</Story>
