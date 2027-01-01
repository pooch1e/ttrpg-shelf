<!--
  CampaignPicker — wraps a module that belongs to a campaign: picks the active
  campaign, shared by every module, and creates, renames and deletes them. The
  module's own content is shown below, and starts afresh for each campaign.
-->
<script lang="ts">
  import Pencil from "@lucide/svelte/icons/pencil";
  import Plus from "@lucide/svelte/icons/plus";
  import Trash from "@lucide/svelte/icons/trash";
  import { confirm } from "@tauri-apps/plugin-dialog";
  import { onMount, type Snippet } from "svelte";
  import { createCampaign, deleteCampaign, errorMessage, renameCampaign, type Campaign } from "#lib/api.ts";
  import { activeCampaign, campaigns, chooseCampaign, loadCampaigns } from "#lib/campaigns.svelte.ts";
  import { restoreFocus } from "#lib/focus.ts";
  import { plural } from "#lib/format.ts";
  import { Button, Callout, EmptyState, IconButton, InlineEdit, Select } from "#lib/ui/index.ts";

  let { children }: { children: Snippet<[Campaign]> } = $props();

  let active = $derived(activeCampaign());
  let naming = $state<"new" | "rename" | null>(null);
  let error = $state<string | null>(null);
  let bar = $state<HTMLElement>();

  async function attempt(action: () => Promise<void>) {
    error = null;
    try {
      await action();
    } catch (err) {
      error = errorMessage(err);
    }
  }

  function stopNaming() {
    naming = null;
    void restoreFocus(bar);
  }

  async function commitName(name: string) {
    const renaming = naming === "rename" ? active : undefined;
    await attempt(async () => {
      if (renaming) await renameCampaign(renaming.id, name);
      else chooseCampaign(await createCampaign(name));
      await loadCampaigns();
    });
    stopNaming();
  }

  const remove = () =>
    attempt(async () => {
      // The counts in the list can be out of date, and this warning has to be right.
      await loadCampaigns();
      const campaign = activeCampaign();
      if (!campaign) return;
      const contents = [
        plural(campaign.sessionCount, "session"),
        plural(campaign.noteCount, "note"),
        plural(campaign.characterCount, "character"),
      ].join(", ");
      const message = `Delete the campaign “${campaign.name}”? This also deletes what's in it: ${contents}. It can't be undone.`;
      if (!(await confirm(message, { title: "Delete campaign", kind: "warning", okLabel: "Delete" }))) return;
      await deleteCampaign(campaign.id);
      await loadCampaigns();
      await restoreFocus(bar);
    });

  onMount(() =>
    attempt(async () => {
      await loadCampaigns();
      if (!activeCampaign()) await restoreFocus(bar);
    }),
  );
</script>

<div class="module">
  {#if error}<Callout alert>{error}</Callout>{/if}

  {#if campaigns.loaded}
    <div bind:this={bar}>
      {#if naming}
        <InlineEdit
          label="Campaign name"
          value={naming === "rename" ? active?.name : ""}
          oncommit={commitName}
          oncancel={stopNaming}
        />
      {:else if active}
        <div class="bar">
          <Select
            label="Campaign"
            options={campaigns.list.map((c) => ({ value: String(c.id), label: c.name }))}
            bind:value={() => String(active.id), (id) => chooseCampaign(Number(id))}
          />
          <IconButton icon={Plus} size="small" label="New campaign" onclick={() => (naming = "new")} />
          <IconButton icon={Pencil} size="small" label="Rename campaign" onclick={() => (naming = "rename")} />
          <IconButton icon={Trash} size="small" label="Delete campaign" onclick={remove} />
        </div>
      {:else}
        <EmptyState>
          Create a campaign to keep things for it here.
          {#snippet action()}
            <Button variant="primary" icon={Plus} onclick={() => (naming = "new")}>New campaign</Button>
          {/snippet}
        </EmptyState>
      {/if}
    </div>

    {#if active}
      {#key active.id}{@render children(active)}{/key}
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

  .bar {
    display: flex;
    align-items: center;
    gap: var(--space-1);
  }

  .bar > :global(:first-child) {
    flex: 1;
  }
</style>
