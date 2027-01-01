<!--
  NotePrivacy — a switch that keeps a note from the assistant.
-->
<script lang="ts">
  import { untrack } from "svelte";
  import { createActionRunner } from "#lib/actions.svelte.ts";
  import { setNotePrivate, type Note } from "#lib/api.ts";
  import { Callout, Switch } from "#lib/ui/index.ts";

  let { note }: { note: Pick<Note, "id" | "isPrivate"> } = $props();

  let isPrivate = $state(untrack(() => note.isPrivate));
  const componentId = $props.id();
  const actions = createActionRunner();

  const change = (shouldBePrivate: boolean) =>
    actions.run(async () => {
      isPrivate = shouldBePrivate;
      try {
        await setNotePrivate(note.id, shouldBePrivate);
      } catch (failure) {
        isPrivate = !shouldBePrivate;
        throw failure;
      }
    });
</script>

<label>
  <span>Private</span>
  <Switch
    label="Private"
    aria-describedby={componentId}
    checked={isPrivate}
    onchange={(event) => change(event.currentTarget.checked)}
  />
</label>
<p id={componentId}>
  {isPrivate
    ? "Not sent to the assistant. A chat from before may still quote it."
    : "The assistant can use this note if you ask it something."}
</p>
{#if actions.error}<Callout alert>{actions.error}</Callout>{/if}

<style>
  label {
    display: flex;
    align-items: center;
    justify-content: space-between;
    cursor: pointer;
  }

  p {
    margin: 0;
    color: var(--text-2);
    font-size: var(--fs-smaller);
  }
</style>
