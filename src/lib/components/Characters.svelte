<!--
  Characters — the module for player characters and initiative in the active
  campaign.
-->
<script lang="ts">
  import CampaignCharacters from "#lib/components/CampaignCharacters.svelte";
  import CampaignPicker from "#lib/components/CampaignPicker.svelte";
</script>

<CampaignPicker>
  {#snippet children(campaign)}<CampaignCharacters campaignId={campaign.id} />{/snippet}
</CampaignPicker>
