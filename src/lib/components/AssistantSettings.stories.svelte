<!--
  Stories for AssistantSettings: before and after adding a key, and a test that
  fails. Press Test to see the last one.
-->
<script module lang="ts">
  import { defineMeta } from "@storybook/sveltekit";
  import { chooseProvider } from "#lib/assistant/provider-choice.svelte.ts";
  import { mockBackend } from "../../stories/backend";
  import AssistantSettings from "./AssistantSettings.svelte";

  const { Story } = defineMeta({
    title: "Screens/AssistantSettings",
    component: AssistantSettings,
    beforeEach: () => chooseProvider("claude"),
  });
</script>

<Story name="Key saved" beforeEach={() => mockBackend()}>
  {#snippet template()}<div style="width: 244px"><AssistantSettings /></div>{/snippet}
</Story>
<Story name="No key yet" beforeEach={() => mockBackend({ keys: [] })}>
  {#snippet template()}<div style="width: 244px"><AssistantSettings /></div>{/snippet}
</Story>
<Story
  name="DeepSeek"
  beforeEach={() => {
    mockBackend({ keys: [] });
    chooseProvider("deepseek");
  }}
>
  {#snippet template()}<div style="width: 244px"><AssistantSettings /></div>{/snippet}
</Story>
<Story
  name="Test fails"
  beforeEach={() => mockBackend({ failure: { kind: "noCredit" } })}
  play={async ({ canvas, userEvent }) => {
    await userEvent.click(await canvas.findByRole("button", { name: "Test" }));
    await canvas.findByRole("alert");
  }}
>
  {#snippet template()}<div style="width: 244px"><AssistantSettings /></div>{/snippet}
</Story>
