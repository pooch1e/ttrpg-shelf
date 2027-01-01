<!--
  CampaignNotes — one campaign's notes and sessions: filters notes by session
  or text, adds and edits sessions, and opens a note in the editor.
-->
<script lang="ts" module>
  /** Kept while the app runs, so leaving a note to roll dice brings you back to it. */
  let lastNoteId: number | null = null;
</script>

<script lang="ts">
  import Pencil from "@lucide/svelte/icons/pencil";
  import Plus from "@lucide/svelte/icons/plus";
  import Search from "@lucide/svelte/icons/search";
  import Trash from "@lucide/svelte/icons/trash";
  import { confirm } from "@tauri-apps/plugin-dialog";
  import { onMount } from "svelte";
  import {
    createNote,
    createSession,
    deleteSession,
    errorMessage,
    listCharacters,
    listNotes,
    listSessions,
    updateSession,
    type Character,
    type Note,
    type Session,
    type SessionDetails,
  } from "#lib/api.ts";
  import NoteEditor from "#lib/components/NoteEditor.svelte";
  import NoteList from "#lib/components/NoteList.svelte";
  import SessionForm from "#lib/components/SessionForm.svelte";
  import { restoreFocus } from "#lib/focus.ts";
  import { savesFinished } from "#lib/saver.ts";
  import { nextSession, sessionLabel } from "#lib/sessions.ts";
  import { Button, Callout, EmptyState, IconButton, Select, TextField } from "#lib/ui/index.ts";

  let { campaignId }: { campaignId: number } = $props();

  let sessions = $state<Session[]>([]);
  let characters = $state<Character[]>([]);
  let notes = $state<Note[]>([]);
  let loaded = $state(false);
  let sessionId = $state<number | null>(null);
  let text = $state("");
  let open = $state<Note | null>(null);
  let editing = $state<"new" | "edit" | null>(null);
  let error = $state<string | null>(null);
  let list = $state<HTMLElement>();
  let sessionBar = $state<HTMLElement>();

  let session = $derived(sessions.find((s) => s.id === sessionId));
  let filtering = $derived(sessionId !== null || text.trim() !== "");

  let generation = 0;

  async function load() {
    // Responses can arrive out of order while typing; only the newest wins.
    const current = ++generation;
    await savesFinished();
    const [nextSessions, nextCharacters, nextNotes] = await Promise.all([
      listSessions(campaignId),
      listCharacters(campaignId),
      listNotes({ campaign: campaignId, session: sessionId, text }),
    ]);
    if (current !== generation) return;
    sessions = nextSessions;
    characters = nextCharacters;
    notes = nextNotes;
    loaded = true;
  }

  async function attempt(action: () => Promise<void>) {
    error = null;
    try {
      await action();
    } catch (err) {
      error = errorMessage(err);
    }
  }

  function show(note: Note | null) {
    open = note;
    lastNoteId = note?.id ?? null;
  }

  function filterBySession(id: number | null) {
    sessionId = id;
    void attempt(load);
  }

  const addNote = () => attempt(async () => show(await createNote(campaignId, { sessionId, characterId: null })));

  const closeNote = () =>
    attempt(async () => {
      show(null);
      await load();
      await restoreFocus(list);
    });

  function stopEditing() {
    editing = null;
    void restoreFocus(sessionBar);
  }

  const saveSession = (details: SessionDetails) =>
    attempt(async () => {
      if (editing === "edit" && session) await updateSession(session.id, details);
      else sessionId = await createSession(campaignId, details);
      await load();
      stopEditing();
    });

  const removeSession = () =>
    attempt(async () => {
      if (!session) return;
      const message = `Delete session ${session.number}? Its notes stay, and move to the campaign.`;
      if (!(await confirm(message, { title: "Delete session", kind: "warning", okLabel: "Delete" }))) return;
      await deleteSession(session.id);
      sessionId = null;
      await load();
      await restoreFocus(sessionBar);
    });

  onMount(() =>
    attempt(async () => {
      await load();
      show(notes.find((n) => n.id === lastNoteId) ?? null);
      if (!open) await restoreFocus(list);
    }),
  );
</script>

{#if error}<Callout alert>{error}</Callout>{/if}

{#if open}
  {#key open.id}<NoteEditor note={open} {sessions} {characters} onclose={closeNote} />{/key}
{:else if loaded}
  <div bind:this={sessionBar}>
    {#if editing}
      <SessionForm
        details={editing === "edit" && session ? session : nextSession(sessions)}
        saveLabel={editing === "edit" ? "Save" : "Add session"}
        onsave={saveSession}
        oncancel={stopEditing}
      />
    {:else}
      <div class="bar">
        <Select
          label="Session"
          options={[
            { value: "", label: "All sessions" },
            ...sessions.map((s) => ({ value: String(s.id), label: sessionLabel(s) })),
          ]}
          bind:value={() => String(sessionId ?? ""), (id) => filterBySession(id ? Number(id) : null)}
        />
        <IconButton icon={Plus} size="small" label="New session" onclick={() => (editing = "new")} />
        <IconButton icon={Pencil} size="small" label="Edit session" disabled={!session} onclick={() => (editing = "edit")} />
        <IconButton icon={Trash} size="small" label="Delete session" disabled={!session} onclick={removeSession} />
      </div>
    {/if}
  </div>

  <div class="bar" bind:this={list}>
    <TextField
      label="Search notes"
      placeholder="Search notes"
      shape="search"
      icon={Search}
      bind:value={text}
      oninput={() => attempt(load)}
    />
    <Button icon={Plus} onclick={addNote}>Note</Button>
  </div>

  {#if notes.length > 0}
    <NoteList {notes} {sessions} onopen={show} />
  {:else}
    <EmptyState>{filtering ? "No notes match." : "No notes yet."}</EmptyState>
  {/if}
{/if}

<style>
  .bar {
    display: flex;
    align-items: center;
    gap: var(--space-1);
  }

  .bar > :global(:first-child) {
    flex: 1;
  }
</style>
