<!--
  CharacterEditor — one character: its name, player, stats, sections and notes.
  Every change saves itself, including the last one before the editor closes.
-->
<script lang="ts">
  import ArrowLeft from "@lucide/svelte/icons/arrow-left";
  import Copy from "@lucide/svelte/icons/copy";
  import Plus from "@lucide/svelte/icons/plus";
  import Trash from "@lucide/svelte/icons/trash";
  import { confirm } from "@tauri-apps/plugin-dialog";
  import { onMount, tick, untrack } from "svelte";
  import {
    createNote,
    deleteCharacter,
    errorMessage,
    listNotes,
    updateCharacter,
    type Character,
    type CharacterDetails,
    type Note,
    type Session,
  } from "#lib/api.ts";
  import { UNNAMED } from "#lib/characters.ts";
  import NoteEditor from "#lib/components/NoteEditor.svelte";
  import NoteList from "#lib/components/NoteList.svelte";
  import RowTools from "#lib/components/RowTools.svelte";
  import { restoreFocus } from "#lib/focus.ts";
  import { createSaver, savesFinished } from "#lib/saver.ts";
  import { Button, Callout, IconButton, SectionHeading, TextArea, TextField } from "#lib/ui/index.ts";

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
  let notes = $state<Note[]>([]);
  let note = $state<Note | null>(null);
  let error = $state<string | null>(null);
  let saveError = $state<string | null>(null);
  let statList = $state<HTMLElement>();
  let sectionList = $state<HTMLElement>();
  let top = $state<HTMLElement>();
  let nameEl = $state<HTMLInputElement>();

  let displayName = $derived(details.name || UNNAMED);

  const save = createSaver(
    (next: CharacterDetails) => updateCharacter(id, next),
    (err) => (saveError = err === null ? null : `This character isn't saved: ${errorMessage(err)}`),
  );
  const onedit = () => save($state.snapshot(details));

  async function attempt(action: () => Promise<void>) {
    error = null;
    try {
      await action();
    } catch (err) {
      error = errorMessage(err);
    }
  }

  function swap<T>(list: T[], index: number, step: -1 | 1) {
    [list[index], list[index + step]] = [list[index + step], list[index]];
    onedit();
  }

  async function addStat() {
    details.stats.push({ label: "", value: "" });
    onedit();
    await tick();
    statList?.querySelector<HTMLElement>("li:last-child input")?.focus();
  }

  async function addSection() {
    details.sections.push({ title: "", body: "" });
    onedit();
    await tick();
    sectionList?.querySelector<HTMLElement>("li:last-child input")?.focus();
  }

  function removeStat(index: number) {
    details.stats.splice(index, 1);
    onedit();
    void restoreFocus(statList);
  }

  const removeSection = (index: number) =>
    attempt(async () => {
      const { title, body } = details.sections[index];
      const message = `Delete the section “${title || "Untitled"}” and its text? This can't be undone.`;
      if (body && !(await confirm(message, { title: "Delete section", kind: "warning", okLabel: "Delete" }))) return;
      details.sections.splice(index, 1);
      onedit();
      await restoreFocus(sectionList);
    });

  function onStatKeydown(event: KeyboardEvent) {
    if (event.key === "Enter" && event.target instanceof HTMLInputElement) void addStat();
  }

  async function saved(): Promise<boolean> {
    if (saveError) onedit();
    await savesFinished();
    return !saveError;
  }

  async function close() {
    // Closing would throw away changes that still can't be saved.
    if (await saved()) onclose();
  }

  async function duplicate() {
    if (await saved()) onduplicate($state.snapshot(details));
  }

  const remove = () =>
    attempt(async () => {
      const message = `Delete “${displayName}”? Notes about them stay in the campaign. This can't be undone.`;
      if (!(await confirm(message, { title: "Delete character", kind: "warning", okLabel: "Delete" }))) return;
      await savesFinished();
      await deleteCharacter(id);
      onclose();
    });

  async function loadNotes() {
    await savesFinished();
    notes = await listNotes({ campaign: campaignId, character: id });
  }

  const addNote = () =>
    attempt(async () => void (note = await createNote(campaignId, { sessionId: null, characterId: id })));

  const closeNote = () =>
    attempt(async () => {
      note = null;
      await loadNotes();
      await restoreFocus(top);
    });

  onMount(() => {
    nameEl?.focus();
    void attempt(loadNotes);
  });
</script>

{#if note}
  {#key note.id}<NoteEditor {note} {sessions} {characters} onclose={closeNote} />{/key}
{:else}
  <div class="editor">
    <div class="bar" bind:this={top}>
      <Button variant="ghost" icon={ArrowLeft} onclick={close}>Back</Button>
      <span>
        <IconButton icon={Copy} label="Duplicate character" onclick={duplicate} />
        <IconButton icon={Trash} label="Delete character" onclick={remove} />
      </span>
    </div>
    {#if saveError ?? error}<Callout alert>{saveError ?? error}</Callout>{/if}

    <TextField label="Character name" placeholder="Name" bind:value={details.name} bind:element={nameEl} oninput={onedit} />
    <TextField label="Player name" placeholder="Player" bind:value={details.player} oninput={onedit} />

    <SectionHeading>
      Stats
      {#snippet action()}<Button variant="ghost" icon={Plus} onclick={addStat}>Stat</Button>{/snippet}
    </SectionHeading>
    {#if details.stats.length > 0}
      <!-- Enter in any field adds the next stat, so a whole block can be typed in one go. -->
      <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
      <ul bind:this={statList} onkeydown={onStatKeydown}>
        {#each details.stats as stat, i (stat)}
          {@const name = stat.label || `stat ${i + 1}`}
          <li class="stat">
            <TextField label={`Label of stat ${i + 1}`} placeholder="Label" bind:value={stat.label} oninput={onedit} />
            <TextField label={`Value of ${name}`} placeholder="Value" bind:value={stat.value} oninput={onedit} />
            <RowTools
              label={name}
              canMoveUp={i > 0}
              canMoveDown={i < details.stats.length - 1}
              onmove={(step) => swap(details.stats, i, step)}
              onremove={() => removeStat(i)}
            />
          </li>
        {/each}
      </ul>
    {/if}

    <SectionHeading>
      Sections
      {#snippet action()}<Button variant="ghost" icon={Plus} onclick={addSection}>Section</Button>{/snippet}
    </SectionHeading>
    {#if details.sections.length > 0}
      <ul bind:this={sectionList}>
        {#each details.sections as section, i (section)}
          {@const name = section.title || `section ${i + 1}`}
          <li class="section">
            <div class="bar">
              <TextField
                label={`Title of section ${i + 1}`}
                placeholder="Inventory, backstory…"
                bind:value={section.title}
                oninput={onedit}
              />
              <RowTools
                label={name}
                canMoveUp={i > 0}
                canMoveDown={i < details.sections.length - 1}
                onmove={(step) => swap(details.sections, i, step)}
                onremove={() => removeSection(i)}
              />
            </div>
            <TextArea label={`Text of ${name}`} bind:value={section.body} oninput={onedit} />
          </li>
        {/each}
      </ul>
    {/if}

    <SectionHeading>
      Notes
      {#snippet action()}<Button variant="ghost" icon={Plus} onclick={addNote}>Note</Button>{/snippet}
    </SectionHeading>
    {#if notes.length > 0}<NoteList {notes} {sessions} onopen={(opened) => (note = opened)} />{/if}
  </div>
{/if}

<style>
  .editor {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }

  .bar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-1);
  }

  .editor > .bar {
    margin-left: calc(-1 * var(--space-2));
  }

  .section .bar > :global(:first-child) {
    flex: 1;
  }

  ul {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .stat {
    display: grid;
    grid-template-columns: minmax(0, 3fr) minmax(0, 2fr) auto;
    align-items: center;
    gap: var(--space-1);
  }

  .section {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    margin-bottom: var(--space-2);
  }
</style>
