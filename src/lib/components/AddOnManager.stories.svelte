<!--
  Stories for AddOnManager. The extra modules are made up, to show a list with
  settings and with a module that starts off.
-->
<script module lang="ts">
  import NotebookPen from "@lucide/svelte/icons/notebook-pen";
  import Sparkles from "@lucide/svelte/icons/sparkles";
  import { defineMeta } from "@storybook/sveltekit";
  import { moduleChoices } from "#lib/module-choices.svelte.ts";
  import { MODULES, type Module } from "#lib/modules.ts";
  import ExampleSettings from "../../stories/ExampleSettings.svelte";
  import AddOnManager from "./AddOnManager.svelte";
  import DiceRoller from "./DiceRoller.svelte";

  const SEVERAL: Module[] = [
    ...MODULES,
    {
      id: "story-notes",
      title: "Notes",
      description: "Write notes for a campaign or a single session, next to the book you're reading.",
      icon: NotebookPen,
      shortcut: "j",
      content: DiceRoller,
    },
    {
      id: "story-assistant",
      title: "Assistant",
      description: "Needs setting up before it can be used.",
      icon: Sparkles,
      shortcut: "i",
      content: DiceRoller,
      startsOff: true,
      settings: ExampleSettings,
    },
  ];

  const { Story } = defineMeta({
    title: "Screens/AddOnManager",
    component: AddOnManager,
    // It takes focus on mount, which would scroll a page showing every story.
    tags: ["!autodocs"],
    beforeEach: () => {
      for (const id of Object.keys(moduleChoices)) delete moduleChoices[id];
    },
  });
</script>

<Story name="Default">
  {#snippet template()}<div style="width: 268px"><AddOnManager /></div>{/snippet}
</Story>
<Story name="Several, with settings">
  {#snippet template()}<div style="width: 268px"><AddOnManager modules={SEVERAL} /></div>{/snippet}
</Story>
<Story name="Turned off" beforeEach={() => void (moduleChoices.dice = false)}>
  {#snippet template()}<div style="width: 268px"><AddOnManager /></div>{/snippet}
</Story>
