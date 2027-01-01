<!--
  Stories for ModuleFrame.
-->
<script module lang="ts">
  import { defineMeta } from "@storybook/sveltekit";
  import { moduleChoices } from "#lib/module-choices.svelte.ts";
  import { moduleSheet } from "#lib/module-sheet.svelte.ts";
  import { MODULES } from "#lib/modules.ts";
  import ModuleFrame from "./ModuleFrame.svelte";

  function show(openId: string | null, on = true) {
    moduleSheet.openId = openId;
    for (const { id } of MODULES) moduleChoices[id] = on;
  }

  const { Story } = defineMeta({
    title: "Screens/ModuleFrame",
    component: ModuleFrame,
    // It fills the window, so it needs a page to itself.
    tags: ["!autodocs"],
    parameters: { layout: "fullscreen" },
  });
</script>

<Story name="Sheet closed" beforeEach={() => show(null)} asChild>
  <ModuleFrame><p style="padding: 0 16px">The library or reader goes here.</p></ModuleFrame>
</Story>
<Story name="Sheet open" beforeEach={() => show("dice")} asChild>
  <ModuleFrame><p style="padding: 0 16px">The library or reader goes here.</p></ModuleFrame>
</Story>
<Story name="Add-ons open" beforeEach={() => show("add-ons")} asChild>
  <ModuleFrame><p style="padding: 0 16px">The library or reader goes here.</p></ModuleFrame>
</Story>
<Story name="Every module off" beforeEach={() => show(null, false)} asChild>
  <ModuleFrame><p style="padding: 0 16px">The library or reader goes here.</p></ModuleFrame>
</Story>
