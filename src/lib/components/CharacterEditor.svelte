<!--
  CharacterEditor — one character: its name, player, stats, sections and notes.
  Every change saves itself, including the last one before the editor closes.
-->
<script lang="ts">
  import Copy from "@lucide/svelte/icons/copy";
  import Trash from "@lucide/svelte/icons/trash";
  import { onMount, untrack } from "svelte";
  import { createActionRunner } from "#lib/actions.svelte.ts";
  import {
    deleteCharacter,
    updateCharacter,
    type Character,
    type CharacterDetails,
    type Note,
    type Session,
  } from "#lib/api.ts";
  import { createAutosave } from "#lib/autosave.svelte.ts";
  import { UNNAMED_CHARACTER } from "#lib/characters.ts";
  import CharacterNotes from "#lib/components/CharacterNotes.svelte";
  import EditorFrame from "#lib/components/EditorFrame.svelte";
  import NoteEditor from "#lib/components/NoteEditor.svelte";
  import SectionList from "#lib/components/SectionList.svelte";
  import StatList from "#lib/components/StatList.svelte";
  import { confirmDelete } from "#lib/confirm-delete.ts";
  import { restoreFocus } from "#lib/focus.ts";
  import { IconButton, TextField } from "#lib/ui/index.ts";

  interface Props {
    character: Character;
    sessions: Session[];
    characters: Character[];
    /** Called once the character is saved or deleted, and it's time to show the list. */
    onclose: () => void;
    onduplicate: (details: CharacterDetails) => void;
  }

  let { character, sessions, characters, onclose, onduplicate }: Props = $props();

  // The editor is the only writer while it's open, so it keeps its own copy.
  const { id, campaignId } = untrack(() => character);
  let details = $state<CharacterDetails>(
    untrack(() => {
      const { name, player, stats, sections } = $state.snapshot(character);
      return { name, player, stats, sections };
    }),
  );
  let openNote = $state<Note | null>(null);
  let container = $state<HTMLElement>();
  let nameInput = $state<HTMLInputElement>();

  const actions = createActionRunner();
  const autosave = createAutosave(
    (changedDetails: CharacterDetails) => updateCharacter(id, changedDetails),
    "This character isn't saved",
  );
  const saveDetails = () => autosave.save($state.snapshot(details));

  async function close() {
    // Closing would throw away changes that still can't be saved.
    if (await autosave.finish()) onclose();
  }

  async function duplicate() {
    if (await autosave.finish()) onduplicate($state.snapshot(details));
  }

  const remove = () =>
    actions.run(async () => {
      const question = `Delete “${details.name || UNNAMED_CHARACTER}”? Notes about them stay in the campaign. This can't be undone.`;
      if (!(await confirmDelete("character", question))) return;
      // A save that's still running would land on a character that's gone.
      await autosave.finish();
      await deleteCharacter(id);
      onclose();
    });

  function closeNote() {
    openNote = null;
    void restoreFocus(container);
  }

  onMount(() => nameInput?.focus());
</script>

<div class="character" bind:this={container}>
  {#if openNote}
    {#key openNote.id}<NoteEditor note={openNote} {sessions} {characters} onclose={closeNote} />{/key}
  {:else}
    <EditorFrame problem={autosave.error ?? actions.error} onback={close}>
      {#snippet tools()}
        <IconButton icon={Copy} label="Duplicate character" onclick={duplicate} />
        <IconButton icon={Trash} label="Delete character" onclick={remove} />
      {/snippet}
      <TextField
        label="Character name"
        placeholder="Name"
        bind:value={details.name}
        bind:element={nameInput}
        oninput={saveDetails}
      />
      <TextField label="Player name" placeholder="Player" bind:value={details.player} oninput={saveDetails} />
      <StatList bind:stats={details.stats} onedit={saveDetails} />
      <SectionList bind:sections={details.sections} onedit={saveDetails} />
      <CharacterNotes {campaignId} characterId={id} {sessions} onopen={(note) => (openNote = note)} />
    </EditorFrame>
  {/if}
</div>

<style>
  .character {
    display: flex;
    flex: 1;
    flex-direction: column;
  }
</style>
