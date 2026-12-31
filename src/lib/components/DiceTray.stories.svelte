<!--
  Stories for DiceTray: every die landed, and the rolls that change its layout.
-->
<script module lang="ts">
  import { defineMeta } from "@storybook/sveltekit";
  import { roll, type Roll } from "#lib/dice.ts";
  import DiceTray from "./DiceTray.svelte";

  const { Story } = defineMeta({
    title: "Components/DiceTray",
    component: DiceTray,
  });

  function rolled(expression: string, ...faces: number[]): Roll {
    let i = 0;
    const result = roll(expression, () => faces[i++ % faces.length]);
    if (!result.ok) throw new Error(result.error);
    return result.value;
  }

  const EVERY_DIE = [
    rolled("d4", 3),
    rolled("d6", 5),
    rolled("d8", 7),
    rolled("d10", 9),
    rolled("d12", 11),
    rolled("d20", 20),
    rolled("d100", 47),
  ];
</script>

<Story name="Every die">
  {#snippet template()}
    <div class="stage" style="display: grid; grid-template-columns: repeat(3, 236px); gap: 16px">
      {#each EVERY_DIE as die (die.expression)}<DiceTray roll={die} />{/each}
    </div>
  {/snippet}
</Story>

<Story name="Rolling">
  {#snippet template()}
    <div class="stage" style="width: 236px"><DiceTray roll={rolled("2d20", 20, 1)} animate /></div>
  {/snippet}
</Story>

<Story name="Advantage">
  {#snippet template()}
    <div class="stage" style="width: 236px"><DiceTray roll={rolled("2d20kh1", 6, 18)} /></div>
  {/snippet}
</Story>

<Story name="Mixed dice">
  {#snippet template()}
    <div class="stage" style="width: 236px"><DiceTray roll={rolled("1d20+2d6+1d4", 12, 3, 6, 2)} /></div>
  {/snippet}
</Story>

<Story name="More than fit">
  {#snippet template()}
    <div class="stage" style="width: 236px"><DiceTray roll={rolled("9d6", 1, 2, 3, 4, 5, 6)} /></div>
  {/snippet}
</Story>

<style>
  .stage {
    padding: var(--space-4);
    background: var(--stage-bg-deep);
  }
</style>
