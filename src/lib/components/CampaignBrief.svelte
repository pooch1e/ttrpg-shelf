<!--
  CampaignBrief — what the assistant should always know about a campaign, such
  as its tone and house rules. It saves itself as it's typed.
-->
<script lang="ts">
  import { onMount } from "svelte";
  import { createActionRunner } from "#lib/actions.svelte.ts";
  import { getBrief, setBrief } from "#lib/api.ts";
  import { createAutosave } from "#lib/autosave.svelte.ts";
  import { savesFinished } from "#lib/saver.ts";
  import { Callout, TextArea } from "#lib/ui/index.ts";

  let { campaignId }: { campaignId: number } = $props();

  let brief = $state<string | null>(null);

  const actions = createActionRunner();
  const autosave = createAutosave((text: string) => setBrief(campaignId, text), "The brief isn't saved");

  let problem = $derived(autosave.error ?? actions.error);

  onMount(() =>
    actions.run(async () => {
      await savesFinished();
      brief = await getBrief(campaignId);
    }),
  );
</script>

{#if brief !== null}
  <details>
    <summary>Campaign brief{brief.trim() === "" ? " (empty)" : ""}</summary>
    <p>Sent with every question.</p>
    <TextArea
      label="Campaign brief"
      placeholder="System, setting, tone, house rules…"
      rows={6}
      bind:value={brief}
      oninput={() => autosave.save(brief ?? "")}
    />
  </details>
{/if}
{#if problem}<Callout alert>{problem}</Callout>{/if}

<style>
  summary {
    width: fit-content;
    border-radius: var(--radius-s);
    color: var(--text-2);
    font-size: var(--fs-smaller);
    cursor: pointer;
  }

  summary:hover {
    color: var(--text);
  }

  p {
    margin: var(--space-1) 0;
    color: var(--text-2);
    font-size: var(--fs-smaller);
  }
</style>
