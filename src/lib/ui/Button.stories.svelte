<!--
  Stories for Button.
-->
<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import FolderPlus from "@lucide/svelte/icons/folder-plus";
  import Button from "./Button.svelte";

  const { Story } = defineMeta({
    title: "Components/Button",
    component: Button,
    args: { variant: "default", disabled: false },
    argTypes: { icon: { control: false }, children: { control: false } },
  });
</script>

<Story name="Default">
  {#snippet template({ children: _, ...args })}<Button {...args}>Rescan</Button>{/snippet}
</Story>
<Story name="Primary" args={{ variant: "primary" }}>
  {#snippet template({ children: _, ...args })}<Button {...args} icon={FolderPlus}>Add folder</Button>{/snippet}
</Story>
<Story name="Danger" args={{ variant: "danger" }}>
  {#snippet template({ children: _, ...args })}<Button {...args}>Forget book…</Button>{/snippet}
</Story>
<Story name="Ghost" args={{ variant: "ghost" }}>
  {#snippet template({ children: _, ...args })}<Button {...args}>Clear filters</Button>{/snippet}
</Story>
<Story name="Disabled" args={{ variant: "primary", disabled: true }}>
  {#snippet template({ children: _, ...args })}<Button {...args}>Add folder</Button>{/snippet}
</Story>
