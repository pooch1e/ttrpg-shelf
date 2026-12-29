<!--
  Stories for Checkbox.
-->
<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import Checkbox from "./Checkbox.svelte";

  const { Story } = defineMeta({
    title: "Components/Checkbox",
    component: Checkbox,
    args: { label: "Select The Drowned Archive" },
  });
</script>

<Story name="Unchecked" />
<Story name="Checked" args={{ checked: true }} />
<Story name="Mixed" args={{ label: "Select all", indeterminate: true }} />
