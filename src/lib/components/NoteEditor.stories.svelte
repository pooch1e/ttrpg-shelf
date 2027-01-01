<!--
  Stories for NoteEditor.
-->
<script module lang="ts">
  import { mockIPC } from "@tauri-apps/api/mocks";
  import { defineMeta } from "@storybook/sveltekit";
  import { mockBackend } from "../../stories/backend";
  import { characters, notes, sessions } from "../../stories/fixtures";
  import * as worstCase from "../../stories/worst-case";
  import NoteEditor from "./NoteEditor.svelte";

  const { Story } = defineMeta({
    title: "Screens/NoteEditor",
    component: NoteEditor,
    // It takes focus on mount, which would scroll a page showing every story.
    tags: ["!autodocs"],
    args: { note: notes[1], sessions, characters, onclose: () => {} },
  });

  function failEverySave() {
    mockIPC(() => Promise.reject("database or disk is full"));
  }
</script>

<Story name="Writing" beforeEach={() => mockBackend()}>
  {#snippet template(args)}
    <div style="display: flex; width: 268px; height: 500px"><NoteEditor {...args} /></div>
  {/snippet}
</Story>
<Story name="Fails to save once edited" beforeEach={failEverySave}>
  {#snippet template(args)}
    <div style="display: flex; width: 268px; height: 500px"><NoteEditor {...args} /></div>
  {/snippet}
</Story>
<Story
  name="Worst case"
  args={{ note: worstCase.notes[0], sessions: worstCase.sessions, characters: worstCase.characters }}
  beforeEach={() => mockBackend(worstCase)}
>
  {#snippet template(args)}
    <div style="display: flex; width: 268px; height: 500px"><NoteEditor {...args} /></div>
  {/snippet}
</Story>
