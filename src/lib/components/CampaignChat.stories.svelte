<!--
  Stories for CampaignChat.
-->
<script module lang="ts">
  import { defineMeta } from "@storybook/sveltekit";
  import { mockBackend } from "../../stories/backend";
  import { exchanges, worstExchanges } from "../../stories/conversations";
  import CampaignChat from "./CampaignChat.svelte";

  const ask = async ({ canvas, userEvent }: { canvas: any; userEvent: any }) => {
    await userEvent.type(await canvas.findByLabelText("Your question"), "Who is the warden?{Enter}");
  };

  const { Story } = defineMeta({
    title: "Screens/Assistant chat",
    component: CampaignChat,
    // It takes focus on mount, which would scroll a page showing every story.
    tags: ["!autodocs"],
  });
</script>

{#snippet sheet()}
  <div
    style="display: flex; flex-direction: column; gap: 8px; box-sizing: border-box; width: 300px; height: 640px; padding: 4px 16px 16px; overflow-y: auto; background: var(--bg-side)"
  >
    <CampaignChat campaignId={1} />
  </div>
{/snippet}

<Story name="Conversation" beforeEach={() => mockBackend({ exchanges })} template={sheet} />
<Story name="New chat" beforeEach={() => mockBackend()} template={sheet} />
<Story name="Thinking" beforeEach={() => mockBackend({ exchanges, unfinishedReply: "" })} play={ask} template={sheet} />
<Story
  name="Writing"
  beforeEach={() => mockBackend({ unfinishedReply: "The warden counts keys the way other people count" })}
  play={ask}
  template={sheet}
/>
<Story name="Offline" beforeEach={() => mockBackend({ failure: { kind: "offline" } })} play={ask} template={sheet} />
<Story name="No key yet" beforeEach={() => mockBackend({ keys: [] })} template={sheet} />
<Story name="Worst case" beforeEach={() => mockBackend({ exchanges: worstExchanges })} template={sheet} />
