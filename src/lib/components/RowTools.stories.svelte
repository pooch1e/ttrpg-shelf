<!--
  Stories for RowTools.
-->
<script module lang="ts">
  import { defineMeta } from "@storybook/sveltekit";
  import RowTools from "./RowTools.svelte";

  const { Story } = defineMeta({
    title: "Screens/RowTools",
    component: RowTools,
    args: { label: "Stress", canMoveUp: true, canMoveDown: true, onmove: () => {}, onremove: () => {} },
  });
</script>

<Story name="Middle row" />
<Story name="First row" args={{ canMoveUp: false }} />
