<!--
  Stories for ModuleFrame.
-->
<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import { moduleSheet } from "$lib/module-sheet.svelte";
  import ModuleFrame from "./ModuleFrame.svelte";

  const { Story } = defineMeta({
    title: "Screens/ModuleFrame",
    component: ModuleFrame,
    // It fills the window, so it needs a page to itself.
    tags: ["!autodocs"],
    parameters: { layout: "fullscreen" },
  });
</script>

<Story name="Sheet closed" beforeEach={() => void (moduleSheet.openId = null)} asChild>
  <ModuleFrame><p style="padding: 0 16px">The library or reader goes here.</p></ModuleFrame>
</Story>
<Story name="Sheet open" beforeEach={() => void (moduleSheet.openId = "dice")} asChild>
  <ModuleFrame><p style="padding: 0 16px">The library or reader goes here.</p></ModuleFrame>
</Story>
