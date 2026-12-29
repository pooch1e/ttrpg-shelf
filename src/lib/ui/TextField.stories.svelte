<!--
  Stories for TextField.
-->
<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import Search from "@lucide/svelte/icons/search";
  import TextField from "./TextField.svelte";

  const { Story } = defineMeta({
    title: "Components/TextField",
    component: TextField,
    args: { label: "Add a tag", placeholder: "Add a tag" },
    argTypes: { icon: { control: false }, element: { control: false } },
  });
</script>

<Story name="Default" />
<Story name="Search" args={{ label: "Filter by title", placeholder: "Filter by title", shape: "search", icon: Search }} />
<Story name="Invalid" args={{ label: "Dice to roll", value: "2d6++", invalid: true }} />
<Story name="Disabled" args={{ disabled: true }} />
