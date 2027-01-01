<!--
  NoteEditor — writes one note. Every change saves itself, including the last
  one before the editor closes. A note can be linked to one of the campaign's
  sessions, one of its characters, or both.
-->
<script lang="ts">
  import ArrowLeft from "@lucide/svelte/icons/arrow-left";
  import Trash from "@lucide/svelte/icons/trash";
  import { confirm } from "@tauri-apps/plugin-dialog";
  import { onMount, untrack } from "svelte";
  import {
    deleteNote,
    errorMessage,
    moveNote,
    updateNote,
    type Character,
    type Note,
    type NoteLinks,
    type Session,
  } from "#lib/api.ts";
  import { UNNAMED } from "#lib/characters.ts";
  import { createSaver, savesFinished } from "#lib/saver.ts";
  import { sessionLabel } from "#lib/sessions.ts";
  import { Button, Callout, IconButton, Select, TextArea, TextField } from "#lib/ui/index.ts";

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
  let error = $state<string | null>(null);
  let saveError = $state<string | null>(null);
  let titleEl = $state<HTMLInputElement>();
  let bodyEl = $state<HTMLTextAreaElement>();

  const save = createSaver(
    (text: { title: string; body: string }) => updateNote(id, text.title, text.body),
    (err) => (saveError = err === null ? null : `This note isn't saved: ${errorMessage(err)}`),
  );
  const onedit = () => save({ title, body });

  async function link(change: Partial<NoteLinks>) {
    const previous = links;
    links = { ...links, ...change };
    error = null;
    try {
      await moveNote(id, links);
    } catch (err) {
      links = previous;
      error = errorMessage(err);
    }
  }

  async function remove() {
    try {
      const message = `Delete “${title || "Untitled note"}”? This can't be undone.`;
      if (!(await confirm(message, { title: "Delete note", kind: "warning", okLabel: "Delete" }))) return;
      await savesFinished();
      await deleteNote(id);
      onclose();
    } catch (err) {
      error = errorMessage(err);
    }
  }

  async function close() {
    if (saveError) onedit();
    await savesFinished();
    // Closing would throw away text that still can't be saved.
    if (!saveError) onclose();
  }

  onMount(() => (title || body ? bodyEl : titleEl)?.focus());
</script>

<div class="editor">
  <div class="bar">
    <Button variant="ghost" icon={ArrowLeft} onclick={close}>Back</Button>
    <IconButton icon={Trash} label="Delete note" onclick={remove} />
  </div>
  {#if saveError ?? error}<Callout alert>{saveError ?? error}</Callout>{/if}
  <TextField label="Note title" placeholder="Title" bind:value={title} bind:element={titleEl} oninput={onedit} />
  <Select
    label="Session"
    options={[
      { value: "", label: "No session" },
      ...sessions.map((s) => ({ value: String(s.id), label: sessionLabel(s) })),
    ]}
    bind:value={() => String(links.sessionId ?? ""), (value) => link({ sessionId: Number(value) || null })}
  />
  {#if characters.length > 0}
    <Select
      label="Character"
      options={[
        { value: "", label: "No character" },
        ...characters.map((c) => ({ value: String(c.id), label: c.name || UNNAMED })),
      ]}
      bind:value={() => String(links.characterId ?? ""), (value) => link({ characterId: Number(value) || null })}
    />
  {/if}
  <TextArea label="Note" placeholder="Write in Markdown" fill bind:value={body} bind:element={bodyEl} oninput={onedit} />
</div>

<style>
  .editor {
    display: flex;
    flex: 1;
    flex-direction: column;
    gap: var(--space-2);
  }

  .bar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin-left: calc(-1 * var(--space-2));
  }
</style>
