<!--
  Stories for SessionForm.
-->
<script module lang="ts">
  import { defineMeta } from "@storybook/sveltekit";
  import { sessions } from "../../stories/fixtures";
  import SessionForm from "./SessionForm.svelte";

  const { Story } = defineMeta({
    title: "Screens/SessionForm",
    component: SessionForm,
    // It takes focus on mount, which would scroll a page showing every story.
    tags: ["!autodocs"],
    args: { details: sessions[0], saveLabel: "Save", onsave: () => {}, oncancel: () => {} },
  });
</script>

<Story name="Editing">
  {#snippet template(args)}<div style="width: 268px"><SessionForm {...args} /></div>{/snippet}
</Story>
<Story name="New" args={{ details: { number: 4, date: "2026-12-22", title: "" }, saveLabel: "Add session" }}>
  {#snippet template(args)}<div style="width: 268px"><SessionForm {...args} /></div>{/snippet}
</Story>
