<!--
  Stories for DiceRoller.
-->
<script module lang="ts">
  import { defineMeta } from "@storybook/sveltekit";
  import DiceRoller from "./DiceRoller.svelte";

  const { Story } = defineMeta({
    title: "Screens/DiceRoller",
    component: DiceRoller,
    // It takes focus on mount, which would scroll a page showing every story.
    tags: ["!autodocs"],
  });
</script>

<Story name="Default">
  {#snippet template()}<div style="width: 268px"><DiceRoller /></div>{/snippet}
</Story>
