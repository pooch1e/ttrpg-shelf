<!--
  Stories for CombatantRow.
-->
<script module lang="ts">
  import { defineMeta } from "@storybook/sveltekit";
  import CombatantRow from "./CombatantRow.svelte";

  const { Story } = defineMeta({
    title: "Screens/CombatantRow",
    component: CombatantRow,
    args: {
      name: "Glass wolf",
      score: 14,
      isCurrent: false,
      canMoveUp: false,
      canMoveDown: false,
      onscore: () => {},
      onmove: () => {},
      onremove: () => {},
    },
  });
</script>

<Story name="Waiting">
  {#snippet template(args)}<ol style="width: 268px; padding: 0; list-style: none"><CombatantRow {...args} /></ol>{/snippet}
</Story>
<Story name="Their turn, tied" args={{ isCurrent: true, canMoveDown: true }}>
  {#snippet template(args)}<ol style="width: 268px; padding: 0; list-style: none"><CombatantRow {...args} /></ol>{/snippet}
</Story>
<Story name="No score, long name" args={{ name: "The warden of the third lock", score: null }}>
  {#snippet template(args)}<ol style="width: 268px; padding: 0; list-style: none"><CombatantRow {...args} /></ol>{/snippet}
</Story>
