<!--
  Stories for Select.
-->
<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import Select from "./Select.svelte";

  const { Story } = defineMeta({
    title: "Components/Select",
    component: Select,
    args: {
      label: "Sort by",
      value: "title",
      options: [
        { value: "title", label: "Title" },
        { value: "size", label: "Size" },
      ],
    },
  });
</script>

<Story name="Default" />
<Story name="Quiet" args={{ quiet: true }} />
