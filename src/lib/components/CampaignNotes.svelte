<!--
  CampaignNotes — one campaign's notes: lists them, filters them by session or
  text, and opens one in the editor.
-->
<script lang="ts" module>
  /** Kept while the app runs, so leaving a note to roll dice brings you back to it. */
  let lastNoteId: number | null = null;
</script>

<script lang="ts">
  import Plus from "@lucide/svelte/icons/plus";
  import Search from "@lucide/svelte/icons/search";
  import { onMount } from "svelte";
  import { createActionRunner } from "#lib/actions.svelte.ts";
  import {
    createNote,
    listCharacters,
    listNotes,
    listSessions,
    type Character,
    type Note,
    type Session,
  } from "#lib/api.ts";
  import NoteEditor from "#lib/components/NoteEditor.svelte";
  import NoteList from "#lib/components/NoteList.svelte";
  import SessionPicker from "#lib/components/SessionPicker.svelte";
  import { restoreFocus } from "#lib/focus.ts";
  import { savesFinished } from "#lib/saver.ts";
  import { Button, Callout, ControlRow, EmptyState, TextField } from "#lib/ui/index.ts";

  let { campaignId }: { campaignId: number } = $props();

  let sessions = $state<Session[]>([]);
  let characters = $state<Character[]>([]);
  let notes = $state<Note[]>([]);
  let isLoaded = $state(false);
  let sessionId = $state<number | null>(null);
  let searchText = $state("");
  let openNote = $state<Note | null>(null);
  let searchRow = $state<HTMLElement>();

  let isFiltering = $derived(sessionId !== null || searchText.trim() !== "");

  const actions = createActionRunner();
  let newestLoad = 0;

  async function load() {
    // Responses can arrive out of order while typing; only the newest counts.
    const thisLoad = ++newestLoad;
    await savesFinished();
    const [loadedSessions, loadedCharacters, loadedNotes] = await Promise.all([
      listSessions(campaignId),
      listCharacters(campaignId),
      listNotes({ campaign: campaignId, session: sessionId, text: searchText }),
    ]);
    if (thisLoad !== newestLoad) return;
    sessions = loadedSessions;
    characters = loadedCharacters;
    notes = loadedNotes;
    isLoaded = true;
  }

  function showNote(note: Note | null) {
    openNote = note;
    lastNoteId = note?.id ?? null;
  }

  function showSession(id: number | null) {
    sessionId = id;
    return actions.run(load);
  }

  const addNote = () => actions.run(async () => showNote(await createNote(campaignId, { sessionId, characterId: null })));

  const closeNote = () =>
    actions.run(async () => {
      showNote(null);
      await load();
      await restoreFocus(searchRow);
    });

  onMount(() =>
    actions.run(async () => {
      await load();
      showNote(notes.find((note) => note.id === lastNoteId) ?? null);
      if (!openNote) await restoreFocus(searchRow);
    }),
  );
</script>

{#if actions.error}<Callout alert>{actions.error}</Callout>{/if}

{#if openNote}
  {#key openNote.id}<NoteEditor note={openNote} {sessions} {characters} onclose={closeNote} />{/key}
{:else if isLoaded}
  <SessionPicker {campaignId} {sessions} chosenId={sessionId} onchange={showSession} />

  <div bind:this={searchRow}>
    <ControlRow>
      <TextField
        label="Search notes"
        placeholder="Search notes"
        shape="search"
        icon={Search}
        bind:value={searchText}
        oninput={() => actions.run(load)}
      />
      <Button icon={Plus} onclick={addNote}>Note</Button>
    </ControlRow>
  </div>

  {#if notes.length > 0}
    <NoteList {notes} {sessions} onopen={showNote} />
  {:else}
    <EmptyState>{isFiltering ? "No notes match." : "No notes yet."}</EmptyState>
  {/if}
{/if}
