<!--
  CharacterNotes — the notes about one character, and a button to write another.
-->
<script lang="ts">
  import Plus from "@lucide/svelte/icons/plus";
  import { onMount } from "svelte";
  import { createActionRunner } from "#lib/actions.svelte.ts";
  import { createNote, listNotes, type Note, type Session } from "#lib/api.ts";
  import NoteList from "#lib/components/NoteList.svelte";
  import { savesFinished } from "#lib/saver.ts";
  import { Button, Callout, SectionHeading } from "#lib/ui/index.ts";

  interface Props {
    campaignId: number;
    characterId: number;
    sessions: Session[];
    onopen: (note: Note) => void;
  }

  let { campaignId, characterId, sessions, onopen }: Props = $props();
  let notes = $state<Note[]>([]);

  const actions = createActionRunner();

  const addNote = () =>
    actions.run(async () => onopen(await createNote(campaignId, { sessionId: null, characterId })));

  onMount(() =>
    actions.run(async () => {
      await savesFinished();
      notes = await listNotes({ campaign: campaignId, character: characterId });
    }),
  );
</script>

<SectionHeading>
  Notes
  {#snippet action()}<Button variant="ghost" icon={Plus} onclick={addNote}>Note</Button>{/snippet}
</SectionHeading>

{#if actions.error}<Callout alert>{actions.error}</Callout>{/if}
{#if notes.length > 0}<NoteList {notes} {sessions} {onopen} />{/if}
