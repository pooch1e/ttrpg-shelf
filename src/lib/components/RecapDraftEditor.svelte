<!--
  RecapDraftEditor — both parts of a draft recap, which save themselves as
  they're edited. They only become notes when you say so.
-->
<script lang="ts">
  import { untrack } from "svelte";
  import { saveRecapDraft, type RecapDraft } from "#lib/api.ts";
  import { describeEnding } from "#lib/assistant/replies.ts";
  import { createAutosave } from "#lib/autosave.svelte.ts";
  import StickyProblem from "#lib/components/StickyProblem.svelte";
  import { Button, TextArea } from "#lib/ui/index.ts";

  interface Props {
    sessionId: number;
    draft: RecapDraft;
    /** Called once every edit is saved. */
    onsave: () => void;
  }

  let { sessionId, draft, onsave }: Props = $props();

  // The editor is the only writer while it's open, so it keeps its own copy.
  let players = $state(untrack(() => draft.players));
  let gm = $state(untrack(() => draft.gm));
  const wasSplit = untrack(() => draft.players !== "");

  let endingText = $derived(describeEnding(draft.ending, "the provider"));

  const autosave = createAutosave(
    (edited: RecapDraft) => saveRecapDraft(sessionId, edited),
    "These changes aren't saved",
  );
  const saveText = () => autosave.save({ players, gm, ending: draft.ending });

  async function save() {
    if (await autosave.finish()) onsave();
  }
</script>

{#if endingText}<p>{endingText}</p>{/if}

<h3>For players</h3>
{#if !wasSplit}<p>The reply wasn't clearly split, so all of it is below. Copy over what's safe to share.</p>{/if}
<TextArea label="For players" rows={8} bind:value={players} oninput={saveText} />

<h3>For the GM</h3>
<TextArea label="For the GM" rows={12} bind:value={gm} oninput={saveText} />

<div>
  <Button variant="primary" disabled={(players + gm).trim() === ""} onclick={save}>Save as notes</Button>
</div>
<StickyProblem problem={autosave.error} />

<style>
  h3 {
    margin: var(--space-2) 0 0;
    font-size: inherit;
    font-weight: 500;
  }

  p {
    margin: 0;
    color: var(--text-2);
    font-size: var(--fs-smaller);
  }
</style>
