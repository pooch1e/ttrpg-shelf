<!--
  Stories for SegmentedControl.
-->
<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import SegmentedControl from "./SegmentedControl.svelte";

  const { Story } = defineMeta({
    title: "Components/SegmentedControl",
    component: SegmentedControl,
  });

  let mode = $state("all");
</script>

<Story name="Default" asChild>
  <SegmentedControl
    label="Match tags"
    options={[
      { value: "all", label: "All" },
      { value: "any", label: "Any" },
    ]}
    value={mode}
    onchange={(next) => (mode = next)}
  />
</Story>
