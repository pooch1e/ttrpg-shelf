<!--
  CampaignPicker — wraps a module that belongs to a campaign: picks the active
  campaign, shared by every module, and creates, renames and deletes them. The
  module's own content is shown below, and starts afresh for each campaign.
-->
<script lang="ts">
  import Pencil from "@lucide/svelte/icons/pencil";
  import Plus from "@lucide/svelte/icons/plus";
  import Trash from "@lucide/svelte/icons/trash";
  import { onMount, type Snippet } from "svelte";
  import { createActionRunner } from "#lib/actions.svelte.ts";
  import { createCampaign, deleteCampaign, renameCampaign, type Campaign } from "#lib/api.ts";
  import { forgetCampaign } from "#lib/assistant/forget.ts";
  import { activeCampaign, campaigns, chooseCampaign, loadCampaigns } from "#lib/campaigns.svelte.ts";
  import { confirmDelete } from "#lib/confirm-delete.ts";
  import { restoreFocus } from "#lib/focus.ts";
  import { plural } from "#lib/format.ts";
  import { Button, Callout, ControlRow, EmptyState, IconButton, InlineEdit, Select } from "#lib/ui/index.ts";

  let { children }: { children: Snippet<[Campaign]> } = $props();

  let chosenCampaign = $derived(activeCampaign());
  let naming = $state<"new" | "rename" | null>(null);
  let container = $state<HTMLElement>();

  const actions = createActionRunner();

  function stopNaming() {
    naming = null;
    void restoreFocus(container);
  }

  async function commitName(name: string) {
    const renamedCampaign = naming === "rename" ? chosenCampaign : undefined;
    await actions.run(async () => {
      if (renamedCampaign) await renameCampaign(renamedCampaign.id, name);
      else chooseCampaign(await createCampaign(name));
      await loadCampaigns();
    });
    stopNaming();
  }

  const removeCampaign = () =>
    actions.run(async () => {
      // The counts in the list can be out of date, and this warning has to be right.
      await loadCampaigns();
      const campaign = activeCampaign();
      if (!campaign) return;
      const contents = [
        plural(campaign.sessionCount, "session"),
        plural(campaign.noteCount, "note"),
        plural(campaign.characterCount, "character"),
      ].join(", ");
      const question = `Delete the campaign “${campaign.name}”? This also deletes what's in it: ${contents}, and any chat and transcripts. It can't be undone.`;
      if (!(await confirmDelete("campaign", question))) return;
      await deleteCampaign(campaign.id);
      forgetCampaign(campaign.id);
      await loadCampaigns();
      await restoreFocus(container);
    });

  onMount(() =>
    actions.run(async () => {
      await loadCampaigns();
      if (!activeCampaign()) await restoreFocus(container);
    }),
  );
</script>

<div class="module">
  {#if actions.error}<Callout alert>{actions.error}</Callout>{/if}

  {#if campaigns.loaded}
    <div bind:this={container}>
      {#if naming}
        <InlineEdit
          label="Campaign name"
          value={naming === "rename" ? chosenCampaign?.name : ""}
          oncommit={commitName}
          oncancel={stopNaming}
        />
      {:else if chosenCampaign}
        <ControlRow>
          <Select
            label="Campaign"
            options={campaigns.list.map(({ id, name }) => ({ value: String(id), label: name }))}
            bind:value={() => String(chosenCampaign.id), (id) => chooseCampaign(Number(id))}
          />
          <IconButton icon={Plus} size="small" label="New campaign" onclick={() => (naming = "new")} />
          <IconButton icon={Pencil} size="small" label="Rename campaign" onclick={() => (naming = "rename")} />
          <IconButton icon={Trash} size="small" label="Delete campaign" onclick={removeCampaign} />
        </ControlRow>
      {:else}
        <EmptyState>
          Create a campaign to keep things for it here.
          {#snippet action()}
            <Button variant="primary" icon={Plus} onclick={() => (naming = "new")}>New campaign</Button>
          {/snippet}
        </EmptyState>
      {/if}
    </div>

    {#if chosenCampaign}
      {#key chosenCampaign.id}{@render children(chosenCampaign)}{/key}
    {/if}
  {/if}
</div>

<style>
  .module {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    min-height: 100%;
  }
</style>
