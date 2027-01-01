<!--
  CampaignRecap — picks which of a campaign's sessions to write a recap of.
-->
<script lang="ts" module>
  /** Kept while the app runs, so looking something up brings you back to the same session. */
  let lastSessionId: number | null = null;
</script>

<script lang="ts">
  import { onMount } from "svelte";
  import { createActionRunner } from "#lib/actions.svelte.ts";
  import { listSessions, type Session } from "#lib/api.ts";
  import SessionPicker from "#lib/components/SessionPicker.svelte";
  import SessionRecap from "#lib/components/SessionRecap.svelte";
  import { Callout, EmptyState } from "#lib/ui/index.ts";

  let { campaignId }: { campaignId: number } = $props();

  let sessions = $state.raw<Session[] | null>(null);
  let sessionId = $state<number | null>(null);
  let chosenSession = $derived(sessions?.find(({ id }) => id === sessionId));

  const actions = createActionRunner();

  const showSession = (id: number | null) =>
    actions.run(async () => {
      sessions = await listSessions(campaignId);
      sessionId = id;
      lastSessionId = id;
    });

  onMount(() =>
    actions.run(async () => {
      sessions = await listSessions(campaignId);
      // The newest comes first, and it's nearly always the one to write up.
      sessionId = (sessions.find(({ id }) => id === lastSessionId) ?? sessions[0])?.id ?? null;
    }),
  );
</script>

{#if actions.error}<Callout alert>{actions.error}</Callout>{/if}

{#if sessions}
  <SessionPicker {campaignId} {sessions} chosenId={sessionId} noneLabel="Choose a session" onchange={showSession} />
  {#if chosenSession}
    {#key chosenSession.id}<SessionRecap session={chosenSession} />{/key}
  {:else}
    <EmptyState>{sessions.length > 0 ? "Choose the session to recap." : "Add the session you played first."}</EmptyState>
  {/if}
{/if}
