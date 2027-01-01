<!--
  Stories for ControlRow.
-->
<script module lang="ts">
  import Plus from "@lucide/svelte/icons/plus";
  import Trash from "@lucide/svelte/icons/trash";
  import { defineMeta } from "@storybook/sveltekit";
  import Button from "./Button.svelte";
  import ControlRow from "./ControlRow.svelte";
  import IconButton from "./IconButton.svelte";
  import Select from "./Select.svelte";
  import TextField from "./TextField.svelte";

  const { Story } = defineMeta({ title: "Components/ControlRow", component: ControlRow });
</script>

<Story name="Field and button">
  {#snippet template()}
    <div style="width: 268px">
      <ControlRow>
        <TextField label="Search notes" placeholder="Search notes" />
        <Button icon={Plus}>Note</Button>
      </ControlRow>
    </div>
  {/snippet}
</Story>
<Story name="Menu and tools">
  {#snippet template()}
    <div style="width: 268px">
      <ControlRow>
        <Select label="Campaign" options={[{ value: "1", label: "The Glass Waste, which goes on and on and on" }]} />
        <IconButton icon={Plus} size="small" label="New campaign" />
        <IconButton icon={Trash} size="small" label="Delete campaign" />
      </ControlRow>
    </div>
  {/snippet}
</Story>
