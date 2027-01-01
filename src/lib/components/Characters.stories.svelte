<!--
  Stories for Characters.
-->
<script module lang="ts">
  import { defineMeta } from "@storybook/sveltekit";
  import { mockBackend } from "../../stories/backend";
  import * as worstCase from "../../stories/worst-case";
  import Characters from "./Characters.svelte";

  const { Story } = defineMeta({
    title: "Screens/Characters",
    component: Characters,
    // It takes focus on mount, which would scroll a page showing every story.
    tags: ["!autodocs"],
  });
</script>

<Story name="Characters" beforeEach={() => mockBackend()}>
  {#snippet template()}<div style="width: 268px"><Characters /></div>{/snippet}
</Story>
<Story name="No characters yet" beforeEach={() => mockBackend({ characters: [] })}>
  {#snippet template()}<div style="width: 268px"><Characters /></div>{/snippet}
</Story>
<Story name="Worst case" beforeEach={() => mockBackend(worstCase)}>
  {#snippet template()}<div style="width: 268px"><Characters /></div>{/snippet}
</Story>
