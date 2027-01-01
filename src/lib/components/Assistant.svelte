<!--
  Assistant — the module that answers questions about the active campaign and
  writes recaps of its sessions.
-->
<script lang="ts">
  import CampaignAssistant from "#lib/components/CampaignAssistant.svelte";
  import CampaignPicker from "#lib/components/CampaignPicker.svelte";
</script>

<CampaignPicker>
  {#snippet children(campaign)}<CampaignAssistant campaignId={campaign.id} />{/snippet}
</CampaignPicker>
