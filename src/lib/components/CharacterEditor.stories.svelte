<!--
  Stories for CharacterEditor.
-->
<script module lang="ts">
  import { defineMeta } from "@storybook/sveltekit";
  import { mockBackend } from "../../stories/backend";
  import { characters, sessions } from "../../stories/fixtures";
  import CharacterEditor from "./CharacterEditor.svelte";

  const { Story } = defineMeta({
    title: "Screens/CharacterEditor",
    component: CharacterEditor,
    // It takes focus on mount, which would scroll a page showing every story.
    tags: ["!autodocs"],
    args: { character: characters[0], characters, sessions, onclose: () => {}, onduplicate: () => {} },
  });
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
