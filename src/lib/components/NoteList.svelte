<!--
  NoteList — notes as rows with their title, session, first words and whether
  they're private. A row
  opens its note.
-->
<script lang="ts">
  import type { Note, Session } from "#lib/api.ts";
  import { ListRow } from "#lib/ui/index.ts";

  interface Props {
    notes: Note[];
    sessions: Session[];
    onopen: (note: Note) => void;
  }

  let { notes, sessions, onopen }: Props = $props();

  /** The row shows one line, so a very long note is cut short to keep the list quick. */
  const PREVIEW_LENGTH = 200;

  function noteFact({ sessionId, isPrivate }: Note): string {
    const session = sessions.find(({ id }) => id === sessionId);
    return [session && `Session ${session.number}`, isPrivate && "Private"].filter(Boolean).join(" · ");
  }
</script>

<ul>
  {#each notes as note (note.id)}
    <ListRow
      title={note.title || "Untitled note"}
      fact={noteFact(note)}
      detail={note.body.slice(0, PREVIEW_LENGTH) || "Empty"}
      onopen={() => onopen(note)}
    />
  {/each}
</ul>

<style>
  ul {
    margin: 0;
    padding: 0;
  }
</style>
