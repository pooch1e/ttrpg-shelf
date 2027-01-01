<!--
  NoteEditor — writes one note. Every change saves itself, including the last
  one before the editor closes. A note can be linked to one of the campaign's
  sessions, one of its characters, or both.
-->
<script lang="ts">
  import Trash from "@lucide/svelte/icons/trash";
  import { onMount, untrack } from "svelte";
  import { createActionRunner } from "#lib/actions.svelte.ts";
  import {
    deleteNote,
    moveNote,
    updateNote,
    type Character,
    type Note,
    type NoteLinks,
    type Session,
  } from "#lib/api.ts";
  import { createAutosave } from "#lib/autosave.svelte.ts";
  import { UNNAMED_CHARACTER } from "#lib/characters.ts";
  import EditorFrame from "#lib/components/EditorFrame.svelte";
  import NotePrivacy from "#lib/components/NotePrivacy.svelte";
  import { confirmDelete } from "#lib/confirm-delete.ts";
  import { sessionLabel } from "#lib/sessions.ts";
  import { IconButton, Select, TextArea, TextField } from "#lib/ui/index.ts";

  interface Props {
    note: Note;
    sessions: Session[];
    characters: Character[];
    /** Called once the note is saved or deleted, and it's time to show the list. */
    onclose: () => void;
  }

  let { note, sessions, characters, onclose }: Props = $props();

  // The editor is the only writer while it's open, so it keeps its own copy.
  const id = untrack(() => note.id);
  let title = $state(untrack(() => note.title));
  let body = $state(untrack(() => note.body));
  let links = $state.raw<NoteLinks>(untrack(() => ({ sessionId: note.sessionId, characterId: note.characterId })));
  let titleInput = $state<HTMLInputElement>();
  let bodyInput = $state<HTMLTextAreaElement>();

  const actions = createActionRunner();
  const autosave = createAutosave(
    (text: { title: string; body: string }) => updateNote(id, text.title, text.body),
    "This note isn't saved",
  );
  const saveText = () => autosave.save({ title, body });

  const changeLinks = (changedLinks: Partial<NoteLinks>) =>
    actions.run(async () => {
      const previousLinks = links;
      links = { ...links, ...changedLinks };
      try {
        await moveNote(id, links);
      } catch (failure) {
        links = previousLinks;
        throw failure;
      }
    });

  const remove = () =>
    actions.run(async () => {
      if (!(await confirmDelete("note", `Delete “${title || "Untitled note"}”? This can't be undone.`))) return;
      // A save that's still running would land on a note that's gone.
      await autosave.finish();
      await deleteNote(id);
      onclose();
    });

  async function close() {
    // Closing would throw away text that still can't be saved.
    if (await autosave.finish()) onclose();
  }

  onMount(() => (title || body ? bodyInput : titleInput)?.focus());
</script>

<EditorFrame problem={autosave.error ?? actions.error} onback={close}>
  {#snippet tools()}<IconButton icon={Trash} label="Delete note" onclick={remove} />{/snippet}
  <TextField label="Note title" placeholder="Title" bind:value={title} bind:element={titleInput} oninput={saveText} />
  <Select
    label="Session"
    options={[
      { value: "", label: "No session" },
      ...sessions.map((session) => ({ value: String(session.id), label: sessionLabel(session) })),
    ]}
    bind:value={() => String(links.sessionId ?? ""), (value) => changeLinks({ sessionId: Number(value) || null })}
  />
  {#if characters.length > 0}
    <Select
      label="Character"
      options={[
        { value: "", label: "No character" },
        ...characters.map(({ id, name }) => ({ value: String(id), label: name || UNNAMED_CHARACTER })),
      ]}
      bind:value={() => String(links.characterId ?? ""), (value) => changeLinks({ characterId: Number(value) || null })}
    />
  {/if}
  <NotePrivacy {note} />
  <TextArea
    label="Note"
    placeholder="Write in Markdown"
    fill
    bind:value={body}
    bind:element={bodyInput}
    oninput={saveText}
  />
</EditorFrame>
