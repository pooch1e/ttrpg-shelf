<!--
  Notes — the module for writing and finding notes, for the active campaign or
  one of its sessions.
-->
<script lang="ts">
  import CampaignNotes from "#lib/components/CampaignNotes.svelte";
  import CampaignPicker from "#lib/components/CampaignPicker.svelte";
</script>

<CampaignPicker>
  {#snippet children(campaign)}<CampaignNotes campaignId={campaign.id} />{/snippet}
</CampaignPicker>
