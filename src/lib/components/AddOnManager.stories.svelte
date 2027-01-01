<!--
  Stories for AddOnManager, with every module that ships.
-->
<script module lang="ts">
  import { defineMeta } from "@storybook/sveltekit";
  import { moduleChoices } from "#lib/module-choices.svelte.ts";
  import { moduleSheet } from "#lib/module-sheet.svelte.ts";
  import { mockBackend } from "../../stories/backend";
  import AddOnManager from "./AddOnManager.svelte";

  const { Story } = defineMeta({
    title: "Screens/AddOnManager",
    component: AddOnManager,
    // It takes focus on mount, which would scroll a page showing every story.
    tags: ["!autodocs"],
    beforeEach: () => {
      for (const id of Object.keys(moduleChoices)) delete moduleChoices[id];
      moduleSheet.settingsId = null;
      mockBackend();
    },
  });
</script>

<Story name="Default">
  {#snippet template()}<div style="width: 268px"><AddOnManager /></div>{/snippet}
</Story>
<Story name="Settings open" beforeEach={() => void (moduleSheet.settingsId = "assistant")}>
  {#snippet template()}<div style="width: 268px"><AddOnManager /></div>{/snippet}
</Story>
<Story name="Turned off" beforeEach={() => void (moduleChoices.dice = false)}>
  {#snippet template()}<div style="width: 268px"><AddOnManager /></div>{/snippet}
</Story>
