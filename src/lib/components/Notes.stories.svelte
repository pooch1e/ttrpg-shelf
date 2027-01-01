<!--
  Stories for Notes, including its campaign picker, session form and editor.
-->
<script module lang="ts">
  import { defineMeta } from "@storybook/sveltekit";
  import { mockBackend } from "../../stories/backend";
  import * as worstCase from "../../stories/worst-case";
  import Notes from "./Notes.svelte";

  const { Story } = defineMeta({
    title: "Screens/Notes",
    component: Notes,
    // It takes focus on mount, which would scroll a page showing every story.
    tags: ["!autodocs"],
  });
</script>

<Story name="Notes" beforeEach={() => mockBackend()}>
  {#snippet template()}<div style="width: 268px; height: 600px"><Notes /></div>{/snippet}
</Story>
<Story name="No notes yet" beforeEach={() => mockBackend({ sessions: [], notes: [] })}>
  {#snippet template()}<div style="width: 268px; height: 600px"><Notes /></div>{/snippet}
</Story>
<Story name="No campaigns yet" beforeEach={() => mockBackend({ campaigns: [] })}>
  {#snippet template()}<div style="width: 268px; height: 600px"><Notes /></div>{/snippet}
</Story>
<Story name="Worst case" beforeEach={() => mockBackend(worstCase)}>
  {#snippet template()}<div style="width: 268px; height: 600px"><Notes /></div>{/snippet}
</Story>
