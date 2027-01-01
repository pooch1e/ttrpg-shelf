<!--
  NoteList — notes as rows with their title, session and first words. A row
  opens its note.
-->
<script lang="ts">
  import type { Note, Session } from "#lib/api.ts";

  interface Props {
    notes: Note[];
    sessions: Session[];
    onopen: (note: Note) => void;
  }

  let { notes, sessions, onopen }: Props = $props();

  let numbers = $derived(new Map(sessions.map((s) => [s.id, s.number])));
</script>

<ul>
  {#each notes as note (note.id)}
    {@const number = note.sessionId === null ? undefined : numbers.get(note.sessionId)}
    <li>
      <button type="button" onclick={() => onopen(note)}>
        <span class="title">{note.title || "Untitled note"}</span>
        {#if number !== undefined}<span class="session">Session {number}</span>{/if}
        <!-- Cut short so a very long note doesn't slow the list; the row shows one line. -->
        <span class="preview">{note.body.slice(0, 200) || "Empty"}</span>
      </button>
    </li>
  {/each}
</ul>

<style>
  ul {
    margin: 0 calc(-1 * var(--space-2));
    padding: 0;
    list-style: none;
  }

  button {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    gap: var(--space-0) var(--space-2);
    width: 100%;
    padding: 6px var(--space-2);
    border: none;
    border-radius: var(--radius-m);
    background: none;
    text-align: left;
    cursor: pointer;
  }

  button:hover {
    background: var(--hover);
  }

  button:focus-visible {
    box-shadow: var(--focus-ring-inset);
  }

  .title {
    font-weight: 500;
  }

  .session,
  .preview {
    color: var(--text-2);
    font-size: var(--fs-smaller);
  }

  .preview {
    grid-column: 1 / -1;
  }

  .title,
  .preview {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>
