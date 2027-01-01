<!--
  Stories for TextArea.
-->
<script module lang="ts">
  import { defineMeta } from "@storybook/sveltekit";
  import TextArea from "./TextArea.svelte";

  const { Story } = defineMeta({
    title: "Components/TextArea",
    component: TextArea,
    args: { label: "Note", placeholder: "Write in Markdown" },
    argTypes: { element: { control: false } },
  });
</script>

<Story name="Empty" />
<Story name="With text" args={{ value: "## The vault\n\n- Three locks, one key\n- The **warden** knows" }} />
<Story name="Disabled" args={{ disabled: true }} />
