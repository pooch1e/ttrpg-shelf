<!--
  ChatComposer — where you type to the assistant. It stays in view at the
  bottom while the conversation scrolls.
-->
<script lang="ts">
  import { onMount, tick } from "svelte";
  import type { Chat } from "#lib/assistant/chat.svelte.ts";
  import { isSendKey, OPENINGS, withOpening } from "#lib/assistant/composer.ts";
  import { restoreFocus } from "#lib/focus.ts";
  import { Button, TextArea } from "#lib/ui/index.ts";

  let { chat, onnewchat }: { chat: Chat; onnewchat: () => void } = $props();

  let box = $state<HTMLTextAreaElement>();
  let boxRow: HTMLElement;

  async function useOpening(opening: string) {
    chat.question = withOpening(opening, chat.question);
    await tick();
    box?.focus();
    box?.setSelectionRange(chat.question.length, chat.question.length);
  }

  function onkeydown(event: KeyboardEvent) {
    if (!isSendKey(event)) return;
    event.preventDefault();
    void chat.send();
  }

  onMount(() => void restoreFocus(boxRow));
</script>

<div class="composer">
  <div class="openings" role="group" aria-label="Start with">
    {#each OPENINGS as { label, text } (label)}
      <Button variant="ghost" onclick={() => useOpening(text)}>{label}</Button>
    {/each}
  </div>
  <div bind:this={boxRow}>
    <TextArea
      label="Your question"
      placeholder="Ask or describe…"
      rows={3}
      bind:value={chat.question}
      bind:element={box}
      {onkeydown}
    />
  </div>
  <div class="actions">
    <Button variant="ghost" disabled={chat.reply.isWriting || chat.exchanges.length === 0} onclick={onnewchat}>
      New chat
    </Button>
    {#if chat.reply.isWriting}
      <Button onclick={chat.reply.stop}>Stop</Button>
    {:else}
      <Button variant="primary" disabled={chat.question.trim() === ""} onclick={chat.send}>Send</Button>
    {/if}
  </div>
</div>

<style>
  .composer {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    position: sticky;
    bottom: 0;
    /* Reaches over the sheet's own padding, so nothing scrolls past below it. */
    margin-bottom: calc(-1 * var(--space-4));
    padding: var(--space-2) 0 var(--space-4);
    background: var(--bg-side);
  }

  .openings,
  .actions {
    display: flex;
    justify-content: space-between;
  }

  .openings {
    margin: 0 calc(-1 * var(--space-2));
  }

  .openings > :global(button) {
    padding: 0 var(--space-2);
    font-size: var(--fs-smaller);
  }

  .actions > :global(:first-child) {
    margin-left: calc(-1 * var(--space-3));
  }
</style>
