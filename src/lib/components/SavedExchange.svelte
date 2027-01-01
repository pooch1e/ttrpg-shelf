<!--
  SavedExchange — a question with its finished reply: how it ended, if not
  normally, what the assistant was given, and buttons to keep it.
-->
<script lang="ts">
  import { createActionRunner } from "#lib/actions.svelte.ts";
  import { createNote, updateNote, type Exchange } from "#lib/api.ts";
  import { PROVIDERS } from "#lib/assistant/providers.ts";
  import { describeEnding, titleFromQuestion } from "#lib/assistant/replies.ts";
  import ChatExchange from "#lib/components/ChatExchange.svelte";
  import ExchangeSources from "#lib/components/ExchangeSources.svelte";
  import { Button, Callout } from "#lib/ui/index.ts";

  let { campaignId, exchange }: { campaignId: number; exchange: Exchange } = $props();

  let isSaved = $state(false);
  let isCopied = $state(false);
  let endingText = $derived(describeEnding(exchange.ending, PROVIDERS[exchange.provider].name));

  const actions = createActionRunner();

  const saveAsNote = () =>
    actions.run(async () => {
      if (isSaved) return;
      isSaved = true;
      try {
        const note = await createNote(campaignId, { sessionId: null, characterId: null });
        await updateNote(note.id, titleFromQuestion(exchange.question), exchange.reply);
      } catch (failure) {
        isSaved = false;
        throw failure;
      }
    });

  const copy = () =>
    actions.run(async () => {
      await navigator.clipboard.writeText(exchange.reply);
      isCopied = true;
    });
</script>

<ChatExchange question={exchange.question} reply={exchange.reply}>
  {#if endingText}<p class="ending">{endingText}</p>{/if}
  {#if exchange.reply}
    <div class="actions">
      <Button variant="ghost" aria-disabled={isSaved} onclick={saveAsNote}>
        {isSaved ? "Saved in Notes" : "Save as note"}
      </Button>
      <Button variant="ghost" onclick={copy} onblur={() => (isCopied = false)}>{isCopied ? "Copied" : "Copy"}</Button>
    </div>
  {/if}
  {#if actions.error}<Callout alert>{actions.error}</Callout>{/if}
  <ExchangeSources sources={exchange.sources} />
</ChatExchange>

<style>
  .ending {
    margin: 0;
    color: var(--text-2);
    font-size: var(--fs-smaller);
    font-style: italic;
  }

  .actions {
    /* Lines the buttons' text up with the reply. */
    margin-left: calc(-1 * var(--space-3));
  }
</style>
