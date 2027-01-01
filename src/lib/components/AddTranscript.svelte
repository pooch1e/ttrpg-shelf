<!--
  AddTranscript — brings in a transcript made by another app, from a file or by
  pasting it.
-->
<script lang="ts">
  import { open } from "@tauri-apps/plugin-dialog";
  import { createActionRunner } from "#lib/actions.svelte.ts";
  import type { Recap } from "#lib/assistant/recap.svelte.ts";
  import { Button, Callout, TextArea } from "#lib/ui/index.ts";

  interface Props {
    recap: Recap;
    onadd: () => void;
    /** Leave out when there's nothing to go back to. */
    oncancel?: () => void;
  }

  let { recap, onadd, oncancel }: Props = $props();

  let isPasting = $state(false);
  let pastedText = $state("");
  let pasteBox = $state<HTMLTextAreaElement>();

  const actions = createActionRunner();

  const chooseFile = () =>
    actions.run(async () => {
      const path = await open({ title: "Import a transcript", filters: [{ name: "Text", extensions: ["txt", "md"] }] });
      if (path === null) return;
      await recap.importFile(path);
      onadd();
    });

  const savePasted = () =>
    actions.run(async () => {
      await recap.paste(pastedText);
      onadd();
    });

  $effect(() => pasteBox?.focus());
</script>

<div class="add">
  {#if isPasting}
    <TextArea label="Transcript" placeholder="Paste the transcript" rows={8} bind:value={pastedText} bind:element={pasteBox} />
    <div>
      <Button variant="primary" disabled={pastedText.trim() === ""} onclick={savePasted}>Keep transcript</Button>
      <Button variant="ghost" onclick={() => (isPasting = false)}>Cancel</Button>
    </div>
  {:else}
    <p>
      Record and transcribe the session in another app, then add its transcript here. Make sure everyone agreed to be
      recorded.
    </p>
    <div>
      <Button onclick={chooseFile}>Import file</Button>
      <Button onclick={() => (isPasting = true)}>Paste text</Button>
      {#if oncancel}<Button variant="ghost" onclick={oncancel}>Cancel</Button>{/if}
    </div>
  {/if}
  {#if actions.error}<Callout alert>{actions.error}</Callout>{/if}
</div>

<style>
  .add {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }

  p {
    margin: 0;
    color: var(--text-2);
  }
</style>
