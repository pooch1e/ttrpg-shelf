<!--
  Stories for IconButton.
-->
<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import Dices from "@lucide/svelte/icons/dices";
  import Pencil from "@lucide/svelte/icons/pencil";
  import IconButton from "./IconButton.svelte";

  const { Story } = defineMeta({
    title: "Components/IconButton",
    component: IconButton,
    args: { icon: Dices, label: "Dice roller", size: "medium" },
    argTypes: { icon: { control: false } },
  });
</script>

<Story name="Default" />
<Story name="Pressed" args={{ "aria-pressed": true }} />
<Story name="Small" args={{ icon: Pencil, label: "Rename", size: "small" }} />
<Story name="Disabled" args={{ disabled: true }} />
