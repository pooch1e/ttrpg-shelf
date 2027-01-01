<!--
  SessionTranscript — the transcript kept with a session: what it is, and ways
  to add, replace or delete it.
-->
<script lang="ts">
  import { createActionRunner } from "#lib/actions.svelte.ts";
  import type { Recap } from "#lib/assistant/recap.svelte.ts";
  import AddTranscript from "#lib/components/AddTranscript.svelte";
  import { confirmDelete } from "#lib/confirm-delete.ts";
  import { restoreFocus } from "#lib/focus.ts";
  import { Button, Callout } from "#lib/ui/index.ts";

  let { recap }: { recap: Recap } = $props();

  let isReplacing = $state(false);
  let container = $state<HTMLElement>();

  const actions = createActionRunner();

  function stopReplacing() {
    isReplacing = false;
    void restoreFocus(container);
  }

  const remove = () =>
    actions.run(async () => {
      const question = "Delete this transcript? Recaps written from it stay. This can't be undone.";
      if (!(await confirmDelete("transcript", question))) return;
      await recap.removeTranscript();
      await restoreFocus(container);
    });
</script>

<div bind:this={container}>
  {#if recap.transcript && !isReplacing}
    <p class="name">{recap.transcript.fileName}</p>
    <p class="detail">{recap.transcript.wordCount.toLocaleString()} words</p>
    <Button disabled={recap.reply.isWriting} onclick={() => (isReplacing = true)}>Replace</Button>
    <Button variant="ghost" disabled={recap.reply.isWriting} onclick={remove}>Delete</Button>
  {:else}
    <AddTranscript {recap} oncancel={isReplacing ? stopReplacing : undefined} onadd={stopReplacing} />
  {/if}
  {#if actions.error}<Callout alert>{actions.error}</Callout>{/if}
</div>

<style>
  p {
    margin: 0;
    overflow-wrap: anywhere;
  }

  .name {
    font-weight: 500;
  }

  .detail {
    margin-bottom: var(--space-2);
    color: var(--text-2);
    font-size: var(--fs-smaller);
  }
</style>
