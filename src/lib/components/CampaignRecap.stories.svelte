<!--
  Stories for CampaignRecap.
-->
<script module lang="ts">
  import { defineMeta } from "@storybook/sveltekit";
  import { mockBackend } from "../../stories/backend";
  import { draft, transcript } from "../../stories/conversations";
  import * as worstCase from "../../stories/worst-case";
  import CampaignRecap from "./CampaignRecap.svelte";

  const write = async ({ canvas, userEvent }: { canvas: any; userEvent: any }) => {
    await userEvent.click(await canvas.findByRole("button", { name: "Write recap" }));
  };

  const worstTranscript = {
    ...transcript,
    fileName: "2026-12-15_recording-of-the-whole-evening_automatically_transcribed_final_v2.md",
    wordCount: 1_284_350,
  };
  const worstDraft = { players: "", gm: "FOR THE GM\n".repeat(60), ending: "interrupted" as const };

  const { Story } = defineMeta({
    title: "Screens/Assistant recap",
    component: CampaignRecap,
    // It takes focus on mount, which would scroll a page showing every story.
    tags: ["!autodocs"],
  });
</script>

{#snippet sheet()}
  <div
    style="display: flex; flex-direction: column; gap: 8px; box-sizing: border-box; width: 300px; height: 720px; padding: 4px 16px 16px; overflow-y: auto; background: var(--bg-side)"
  >
    <CampaignRecap campaignId={1} />
  </div>
{/snippet}

<Story name="No transcript yet" beforeEach={() => mockBackend()} template={sheet} />
<Story
  name="Ready to write"
  beforeEach={() => mockBackend({ recap: { transcript, draft: null, hasRecap: false } })}
  template={sheet}
/>
<Story
  name="Writing"
  beforeEach={() =>
    mockBackend({
      recap: { transcript, draft: null, hasRecap: false },
      unfinishedReply: `FOR PLAYERS\n${draft.players}\n\nFOR THE GM\n- The warden`,
    })}
  play={write}
  template={sheet}
/>
<Story
  name="Draft"
  beforeEach={() => mockBackend({ recap: { transcript, draft, hasRecap: false } })}
  template={sheet}
/>
<Story
  name="Transcript too long"
  beforeEach={() =>
    mockBackend({ recap: { transcript, draft: null, hasRecap: false }, failure: { kind: "tooLong" } })}
  play={write}
  template={sheet}
/>
<Story
  name="No key yet"
  beforeEach={() => mockBackend({ keys: [], recap: { transcript, draft: null, hasRecap: false } })}
  template={sheet}
/>
<Story name="No sessions yet" beforeEach={() => mockBackend({ sessions: [] })} template={sheet} />
<Story
  name="Worst case"
  beforeEach={() =>
    mockBackend({ ...worstCase, recap: { transcript: worstTranscript, draft: worstDraft, hasRecap: true } })}
  template={sheet}
/>
