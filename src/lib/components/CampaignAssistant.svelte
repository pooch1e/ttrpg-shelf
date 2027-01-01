<!--
  CampaignAssistant — the two jobs the assistant does for a campaign, one at a
  time.
-->
<script lang="ts" module>
  type Tab = "chat" | "recap";

  /** Kept while the app runs, so looking something up brings you back to the same tab. */
  let lastTab: Tab = "chat";
</script>

<script lang="ts">
  import CampaignChat from "#lib/components/CampaignChat.svelte";
  import CampaignRecap from "#lib/components/CampaignRecap.svelte";
  import { SegmentedControl } from "#lib/ui/index.ts";

  let { campaignId }: { campaignId: number } = $props();

  let tab = $state(lastTab);

  function showTab(chosenTab: Tab) {
    tab = chosenTab;
    lastTab = chosenTab;
  }
</script>

<div>
  <SegmentedControl
    label="What the assistant should do"
    options={[
      { value: "chat", label: "Chat" },
      { value: "recap", label: "Recap" },
    ]}
    value={tab}
    onchange={showTab}
  />
</div>

{#if tab === "chat"}<CampaignChat {campaignId} />{:else}<CampaignRecap {campaignId} />{/if}
