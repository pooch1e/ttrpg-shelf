<!--
  Stories for Switch.
-->
<script module lang="ts">
  import { defineMeta } from "@storybook/sveltekit";
  import Switch from "./Switch.svelte";

  const { Story } = defineMeta({
    title: "Components/Switch",
    component: Switch,
    args: { label: "Dice roller" },
  });
</script>

<Story name="Off" />
<Story name="On" args={{ checked: true }} />
<Story name="Disabled" args={{ disabled: true }} />
