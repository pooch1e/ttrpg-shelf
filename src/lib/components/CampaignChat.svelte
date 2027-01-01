<!--
  CampaignChat — one campaign's conversation with the assistant, its brief, and
  the box to ask something new.
-->
<script lang="ts">
  import { onMount, untrack } from "svelte";
  import { createActionRunner } from "#lib/actions.svelte.ts";
  import { chatFor } from "#lib/assistant/chat.svelte.ts";
  import { followEnd } from "#lib/assistant/follow-end.ts";
  import { chosenProvider } from "#lib/assistant/provider-choice.svelte.ts";
  import AssistantProblem from "#lib/components/AssistantProblem.svelte";
  import CampaignBrief from "#lib/components/CampaignBrief.svelte";
  import ChatComposer from "#lib/components/ChatComposer.svelte";
  import ChatExchange from "#lib/components/ChatExchange.svelte";
  import NeedsKey from "#lib/components/NeedsKey.svelte";
  import SavedExchange from "#lib/components/SavedExchange.svelte";
  import { confirmDelete } from "#lib/confirm-delete.ts";
  import { showModuleSettings } from "#lib/module-sheet.svelte.ts";
  import { Callout } from "#lib/ui/index.ts";

  let { campaignId }: { campaignId: number } = $props();

  const chat = chatFor(untrack(() => campaignId));
  const actions = createActionRunner();

  function openSettings() {
    chat.reply.dismissProblem();
    showModuleSettings("assistant");
  }

  const startNewChat = () =>
    actions.run(async () => {
      const question = "Delete this chat and start a new one? Replies you saved as notes stay. This can't be undone.";
      if (await confirmDelete("chat", question)) await chat.clear();
    });

  onMount(() => actions.run(chat.load));
</script>

<CampaignBrief {campaignId} />

{#if actions.error}<Callout alert>{actions.error}</Callout>{/if}

{#if chat.isLoaded}
  <div class="chat" {@attach followEnd}>
    <div class="conversation" role="log" aria-label="Conversation" aria-busy={chat.reply.isWriting}>
      {#each chat.exchanges as exchange (exchange.id)}
        <SavedExchange {campaignId} {exchange} />
      {:else}
        {#if !chat.reply.isWriting}
          <p>Ask about this campaign, or for a place, a scene or somebody new. It knows your characters and notes.</p>
        {/if}
      {/each}
      {#if chat.reply.isWriting}
        <!-- Follows on its own, so that asking something always brings its reply into view. -->
        <div {@attach followEnd}>
          <ChatExchange question={chat.askedQuestion} reply={chat.reply.text}>
            <p>{chat.reply.text ? "Writing…" : "Thinking…"}</p>
          </ChatExchange>
        </div>
      {/if}
      {#if chat.reply.problem}
        <AssistantProblem
          problem={chat.reply.problem}
          provider={chat.reply.provider}
          onretry={chat.send}
          onsettings={openSettings}
        />
      {/if}
      {#if chat.previousProviderName}
        <Callout>
          {chat.previousProviderName} wrote the last reply. Your next question also sends this chat to
          {chosenProvider().company}. Choose New chat to avoid that.
        </Callout>
      {/if}
    </div>

    <NeedsKey><ChatComposer {chat} onnewchat={startNewChat} /></NeedsKey>
  </div>
{/if}

<style>
  .chat,
  .conversation {
    display: flex;
    flex: 1;
    flex-direction: column;
  }

  .conversation {
    gap: var(--space-4);
    padding: var(--space-2) 0;
  }

  p {
    margin: 0;
    color: var(--text-2);
  }
</style>
