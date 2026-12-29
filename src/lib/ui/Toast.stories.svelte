<!--
  Stories for Toast.
-->
<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import Button from "./Button.svelte";
  import Toast from "./Toast.svelte";

  const { Story } = defineMeta({
    title: "Components/Toast",
    component: Toast,
    // It is fixed to the window corner, so stories would stack in a docs page.
    tags: ["!autodocs"],
  });

  let shown = $state(false);
</script>

<Story name="Stays open" args={{ message: "4 added · 1 missing", duration: Infinity, onhide: () => {} }} />
<Story name="Hides itself" asChild>
  <Button onclick={() => (shown = true)}>Rescan</Button>
  {#if shown}<Toast message="Up to date" onhide={() => (shown = false)} />{/if}
</Story>
