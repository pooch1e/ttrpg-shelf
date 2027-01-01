<!--
  Stories for CharacterEditor.
-->
<script module lang="ts">
  import { mockIPC } from "@tauri-apps/api/mocks";
  import { defineMeta } from "@storybook/sveltekit";
  import { mockBackend } from "../../stories/backend";
  import { characters, sessions } from "../../stories/fixtures";
  import * as worstCase from "../../stories/worst-case";
  import CharacterEditor from "./CharacterEditor.svelte";

  const { Story } = defineMeta({
    title: "Screens/CharacterEditor",
    component: CharacterEditor,
    // It takes focus on mount, which would scroll a page showing every story.
    tags: ["!autodocs"],
    args: { character: characters[0], characters, sessions, onclose: () => {}, onduplicate: () => {} },
  });

  function failEverySave() {
    mockIPC((command) => (command === "list_notes" ? [] : Promise.reject("database or disk is full")));
  }
</script>

<Story name="Fantasy" beforeEach={() => mockBackend()}>
  {#snippet template(args)}<div style="width: 268px"><CharacterEditor {...args} /></div>{/snippet}
</Story>
<Story name="Sci-fi horror" args={{ character: characters[1] }} beforeEach={() => mockBackend()}>
  {#snippet template(args)}<div style="width: 268px"><CharacterEditor {...args} /></div>{/snippet}
</Story>
<Story name="New" args={{ character: characters[2] }} beforeEach={() => mockBackend()}>
  {#snippet template(args)}<div style="width: 268px"><CharacterEditor {...args} /></div>{/snippet}
</Story>
<Story
  name="Worst case"
  args={{ character: worstCase.characters[0], characters: worstCase.characters, sessions: worstCase.sessions }}
  beforeEach={() => mockBackend(worstCase)}
>
  {#snippet template(args)}<div style="width: 268px"><CharacterEditor {...args} /></div>{/snippet}
</Story>
<Story name="Fails to save once edited" beforeEach={failEverySave}>
  {#snippet template(args)}
    <div style="width: 268px; height: 500px; overflow-y: auto"><CharacterEditor {...args} /></div>
  {/snippet}
</Story>
