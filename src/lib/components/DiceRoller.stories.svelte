<!--
  Stories for DiceRoller.
-->
<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import { closeDicePanel, toggleDicePanel } from "$lib/dice-panel.svelte";
  import DiceRoller from "./DiceRoller.svelte";

  const { Story } = defineMeta({
    title: "Screens/DiceRoller",
    component: DiceRoller,
    // It is fixed to the window corner, so it needs a page to itself.
    tags: ["!autodocs"],
    beforeEach: () => {
      closeDicePanel();
      toggleDicePanel();
    },
  });
</script>

<Story name="Default" />
