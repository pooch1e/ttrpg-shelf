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
  import {
    createCharacter,
    errorMessage,
    listCharacters,
    listSessions,
    type Character,
    type CharacterDetails,
    type Session,
  } from "#lib/api.ts";
  import { UNNAMED, copyOf, summary } from "#lib/characters.ts";
  import CharacterEditor from "#lib/components/CharacterEditor.svelte";
  import InitiativeTracker from "#lib/components/InitiativeTracker.svelte";
  import { restoreFocus } from "#lib/focus.ts";
  import { savesFinished } from "#lib/saver.ts";
  import { Button, Callout, EmptyState, SegmentedControl } from "#lib/ui/index.ts";

  let { campaignId }: { campaignId: number } = $props();

  let tab = $state<Tab>(lastTab);
  let characters = $state.raw<Character[]>([]);
  let sessions = $state.raw<Session[]>([]);
  let loaded = $state(false);
  let openId = $state<number | null>(lastCharacterId);
  let error = $state<string | null>(null);
  let list = $state<HTMLElement>();

  let open = $derived(characters.find((c) => c.id === openId));

  async function load() {
    await savesFinished();
    [characters, sessions] = await Promise.all([listCharacters(campaignId), listSessions(campaignId)]);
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

  function show(id: number | null) {
    openId = id;
    lastCharacterId = id;
  }

  const create = (details: CharacterDetails) =>
    attempt(async () => {
      const id = await createCharacter(campaignId, details);
      await load();
      show(id);
    });

  const close = () =>
    attempt(async () => {
      await load();
      show(null);
      await restoreFocus(list);
    });

  const choose = (next: Tab) =>
    attempt(async () => {
      // The other tab may have just edited what this one shows.
      await load();
      tab = next;
      lastTab = next;
    });

  onMount(() =>
    attempt(async () => {
      await load();
      if (tab === "characters" && !open) await restoreFocus(list);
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
    onchange={choose}
  />
</div>

{#if error}<Callout alert>{error}</Callout>{/if}

{#if loaded && tab === "initiative"}
  <InitiativeTracker {campaignId} {characters} />
{:else if loaded && open}
  {#key open.id}
    <CharacterEditor
      character={open}
      {characters}
      {sessions}
      onclose={close}
      onduplicate={(details) => create(copyOf(details))}
    />
  {/key}
{:else if loaded}
  <div bind:this={list}>
    <Button icon={Plus} onclick={() => create({ name: "", player: "", stats: [], sections: [] })}>New character</Button>
    {#if characters.length > 0}
      <ul>
        {#each characters as character (character.id)}
          <li>
            <button type="button" onclick={() => show(character.id)}>
              <span class="name">{character.name || UNNAMED}</span>
              <span class="summary">{summary(character)}</span>
            </button>
          </li>
        {/each}
      </ul>
    {:else}
      <EmptyState>No characters yet.</EmptyState>
    {/if}
  </div>
{/if}

<style>
  ul {
    margin: var(--space-2) calc(-1 * var(--space-2)) 0;
    padding: 0;
    list-style: none;
  }

  button {
    display: grid;
    gap: var(--space-0);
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

  .name {
    font-weight: 500;
  }

  .summary {
    color: var(--text-2);
    font-size: var(--fs-smaller);
  }

  .name,
  .summary {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>
