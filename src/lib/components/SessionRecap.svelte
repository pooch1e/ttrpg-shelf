<!--
  SessionRecap — turns one session's transcript into a draft recap, and the
  draft into notes.
-->
<script lang="ts">
  import { onMount, untrack } from "svelte";
  import { createActionRunner } from "#lib/actions.svelte.ts";
  import type { Session } from "#lib/api.ts";
  import { chosenProvider } from "#lib/assistant/provider-choice.svelte.ts";
  import { recapFor } from "#lib/assistant/recap.svelte.ts";
  import AssistantProblem from "#lib/components/AssistantProblem.svelte";
  import NeedsKey from "#lib/components/NeedsKey.svelte";
  import RecapDraftEditor from "#lib/components/RecapDraftEditor.svelte";
  import RecapInProgress from "#lib/components/RecapInProgress.svelte";
  import SessionTranscript from "#lib/components/SessionTranscript.svelte";
  import { confirmReplace } from "#lib/confirm-replace.ts";
  import { showModuleSettings } from "#lib/module-sheet.svelte.ts";
  import { Button, Callout } from "#lib/ui/index.ts";

  let { session }: { session: Session } = $props();

  const recap = recapFor(untrack(() => session));
  const actions = createActionRunner();

  // A recap from before the sheet closed can be out of date until it loads again.
  let isLoaded = $state(false);
  let isSaved = $state(false);

  function openSettings() {
    recap.reply.dismissProblem();
    showModuleSettings("assistant");
  }

  const write = () =>
    actions.run(async () => {
      const question = "Write a new draft? It replaces this one, including your changes.";
      if (recap.draft && !(await confirmReplace("draft", question))) return;
      isSaved = false;
      await recap.write();
    });

  const save = () =>
    actions.run(async () => {
      const question = `Session ${session.number} already has a recap in Notes. Replace its text with this one?`;
      if (recap.hasRecap && !(await confirmReplace("recap", question))) return;
      await recap.save();
      isSaved = true;
    });

  onMount(() =>
    actions.run(async () => {
      await recap.load();
      isLoaded = true;
    }),
  );
</script>

{#if actions.error}<Callout alert>{actions.error}</Callout>{/if}

{#if isLoaded}
  <SessionTranscript {recap} />

  {#if recap.reply.isWriting}
    <RecapInProgress text={recap.reply.text} onstop={recap.reply.stop} />
  {:else if recap.transcript}
    <NeedsKey>
      <div>
        <p>
          This sends the transcript, the brief, your characters, their players' names and this session's notes to
          {chosenProvider().company}. Private notes stay here.
        </p>
        <Button variant={recap.draft ? "default" : "primary"} onclick={write}>
          {recap.draft ? "Write it again" : "Write recap"}
        </Button>
      </div>
    </NeedsKey>
  {/if}

  {#if recap.reply.problem}
    <AssistantProblem
      problem={recap.reply.problem}
      provider={recap.reply.provider}
      onretry={write}
      onsettings={openSettings}
    />
  {/if}

  {#if recap.draft && !recap.reply.isWriting}
    <RecapDraftEditor sessionId={session.id} draft={recap.draft} onsave={save} />
  {:else if isSaved}
    <p role="status">The recap is in Notes, and the chat can use it from now on.</p>
  {/if}
{/if}

<style>
  p {
    margin: 0 0 var(--space-2);
    color: var(--text-2);
    font-size: var(--fs-smaller);
  }
</style>
