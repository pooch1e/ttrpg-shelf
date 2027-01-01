<!--
  CampaignCharacters — one campaign's characters and its encounter, on two
  tabs. Opening a character shows its editor in place of the list.
-->
<script lang="ts" module>
  type Tab = "characters" | "initiative";

  /** Kept while the app runs, so opening another module and coming back changes nothing. */
  let lastTab: Tab = "characters";
  let lastCharacterId: number | null = null;
</script>

<script lang="ts">
  import Plus from "@lucide/svelte/icons/plus";
  import { onMount } from "svelte";
  import { createActionRunner } from "#lib/actions.svelte.ts";
  import {
    createCharacter,
    listCharacters,
    listSessions,
    type Character,
    type CharacterDetails,
    type Session,
  } from "#lib/api.ts";
  import { UNNAMED_CHARACTER, copyCharacter, summariseCharacter } from "#lib/characters.ts";
  import CharacterEditor from "#lib/components/CharacterEditor.svelte";
  import InitiativeTracker from "#lib/components/InitiativeTracker.svelte";
  import { restoreFocus } from "#lib/focus.ts";
  import { savesFinished } from "#lib/saver.ts";
  import { Button, Callout, EmptyState, ListRow, SegmentedControl } from "#lib/ui/index.ts";

  let { campaignId }: { campaignId: number } = $props();

  let tab = $state<Tab>(lastTab);
  let characters = $state.raw<Character[]>([]);
  let sessions = $state.raw<Session[]>([]);
  let isLoaded = $state(false);
  let openId = $state<number | null>(lastCharacterId);
  let listContainer = $state<HTMLElement>();

  let openCharacter = $derived(characters.find((character) => character.id === openId));

  const actions = createActionRunner();

  async function load() {
    await savesFinished();
    [characters, sessions] = await Promise.all([listCharacters(campaignId), listSessions(campaignId)]);
    isLoaded = true;
  }

  function showCharacter(id: number | null) {
    openId = id;
    lastCharacterId = id;
  }

  const addCharacter = (details: CharacterDetails) =>
    actions.run(async () => {
      const id = await createCharacter(campaignId, details);
      await load();
      showCharacter(id);
    });

  const addBlankCharacter = () => addCharacter({ name: "", player: "", stats: [], sections: [] });

  const closeCharacter = () =>
    actions.run(async () => {
      await load();
      showCharacter(null);
      await restoreFocus(listContainer);
    });

  const showTab = (chosenTab: Tab) =>
    actions.run(async () => {
      // The other tab may have just edited what this one shows.
      await load();
      tab = chosenTab;
      lastTab = chosenTab;
    });

  onMount(() =>
    actions.run(async () => {
      await load();
      if (tab === "characters" && !openCharacter) await restoreFocus(listContainer);
    }),
  );
</script>

<div>
  <SegmentedControl
    label="Show"
    options={[
      { value: "characters", label: "Characters" },
      { value: "initiative", label: "Initiative" },
    ]}
    value={tab}
    onchange={showTab}
  />
</div>

{#if actions.error}<Callout alert>{actions.error}</Callout>{/if}

{#if isLoaded && tab === "initiative"}
  <InitiativeTracker {campaignId} {characters} />
{:else if isLoaded && openCharacter}
  {#key openCharacter.id}
    <CharacterEditor
      character={openCharacter}
      {characters}
      {sessions}
      onclose={closeCharacter}
      onduplicate={(details) => addCharacter(copyCharacter(details))}
    />
  {/key}
{:else if isLoaded}
  <div bind:this={listContainer}>
    <Button icon={Plus} onclick={addBlankCharacter}>New character</Button>
    {#if characters.length > 0}
      <ul>
        {#each characters as character (character.id)}
          <ListRow
            title={character.name || UNNAMED_CHARACTER}
            detail={summariseCharacter(character)}
            onopen={() => showCharacter(character.id)}
          />
        {/each}
      </ul>
    {:else}
      <EmptyState>No characters yet.</EmptyState>
    {/if}
  </div>
{/if}

<style>
  ul {
    margin: var(--space-2) 0 0;
    padding: 0;
  }
</style>
