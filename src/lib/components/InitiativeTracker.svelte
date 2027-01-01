<!--
  InitiativeTracker — runs the campaign's encounter: who's in it, their order,
  whose turn it is and the round. It's saved after every change, so it's still
  there after opening another module or restarting.
-->
<script lang="ts">
  import { confirm } from "@tauri-apps/plugin-dialog";
  import { onMount } from "svelte";
  import { createActionRunner } from "#lib/actions.svelte.ts";
  import { getEncounter, saveEncounter, type Character, type Combatant, type Encounter } from "#lib/api.ts";
  import { createAutosave } from "#lib/autosave.svelte.ts";
  import { UNNAMED_CHARACTER } from "#lib/characters.ts";
  import AddCombatants from "#lib/components/AddCombatants.svelte";
  import CombatantRow from "#lib/components/CombatantRow.svelte";
  import RollMissingForm from "#lib/components/RollMissingForm.svelte";
  import StickyProblem from "#lib/components/StickyProblem.svelte";
  import { restoreFocus } from "#lib/focus.ts";
  import {
    EMPTY_ENCOUNTER,
    addCombatant,
    canMoveCombatant,
    moveCombatant,
    removeCombatant,
    rollMissingScores,
    setScore,
    startNextTurn,
  } from "#lib/initiative.ts";
  import { savesFinished } from "#lib/saver.ts";
  import { Button, EmptyState } from "#lib/ui/index.ts";

  let { campaignId, characters }: { campaignId: number; characters: Character[] } = $props();

  let encounter = $state.raw<Encounter>(EMPTY_ENCOUNTER);
  let isLoaded = $state(false);
  let controls = $state<HTMLElement>();

  let hasStarted = $derived(encounter.turnId !== null);
  let isSomeoneUnscored = $derived(encounter.combatants.some((combatant) => combatant.score === null));
  let absentCharacters = $derived(
    characters.filter(({ id }) => !encounter.combatants.some((combatant) => combatant.characterId === id)),
  );

  const actions = createActionRunner();
  const autosave = createAutosave(
    (changedEncounter: Encounter) => saveEncounter(campaignId, changedEncounter),
    "The encounter isn't saved",
  );

  function change(changedEncounter: Encounter) {
    encounter = changedEncounter;
    autosave.save(changedEncounter);
  }

  /** A character's current name, in case it changed after they joined. */
  function nameOf({ name, characterId }: Combatant): string {
    const character = characters.find(({ id }) => id === characterId);
    return character ? character.name || UNNAMED_CHARACTER : name;
  }

  function addParty() {
    const newcomers = absentCharacters.map(({ id, name }) => ({
      name: name || UNNAMED_CHARACTER,
      score: null,
      characterId: id,
    }));
    change(newcomers.reduce(addCombatant, encounter));
  }

  function remove(id: number) {
    change(removeCombatant(encounter, id));
    void restoreFocus(controls);
  }

  const endEncounter = () =>
    actions.run(async () => {
      const question = "End this encounter? The order, turn and round will be cleared.";
      if (!(await confirm(question, { title: "End encounter", kind: "warning", okLabel: "End" }))) return;
      change(EMPTY_ENCOUNTER);
      await restoreFocus(controls);
    });

  onMount(() =>
    actions.run(async () => {
      await savesFinished();
      encounter = await getEncounter(campaignId);
      isLoaded = true;
      await restoreFocus(controls);
    }),
  );
</script>

{#if isLoaded}
  <div class="controls" bind:this={controls}>
    {#if encounter.combatants.length > 0}
      <div class="turn">
        <Button variant="primary" onclick={() => change(startNextTurn(encounter))}>
          {hasStarted ? "Next turn" : "Start"}
        </Button>
        <span class="round" aria-live="polite">{hasStarted ? `Round ${encounter.round}` : ""}</span>
        <Button variant="ghost" onclick={endEncounter}>End</Button>
      </div>
    {/if}
    <AddCombatants
      partySize={characters.length}
      absentCount={absentCharacters.length}
      onaddname={(name) => change(addCombatant(encounter, { name, score: null, characterId: null }))}
      onaddparty={addParty}
    />
  </div>

  {#if encounter.combatants.length > 0}
    <ol>
      {#each encounter.combatants as combatant (combatant.id)}
        {@const { id, score } = combatant}
        <CombatantRow
          name={nameOf(combatant)}
          {score}
          isCurrent={id === encounter.turnId}
          canMoveUp={canMoveCombatant(encounter, id, -1)}
          canMoveDown={canMoveCombatant(encounter, id, 1)}
          onscore={(newScore) => change(setScore(encounter, id, newScore))}
          onmove={(step) => change(moveCombatant(encounter, id, step))}
          onremove={() => remove(id)}
        />
      {/each}
    </ol>
    <RollMissingForm
      isNeeded={isSomeoneUnscored}
      onroll={(rollScore) => change(rollMissingScores(encounter, rollScore))}
    />
  {:else}
    <EmptyState>Nobody's in the encounter yet.</EmptyState>
  {/if}
{/if}

<StickyProblem problem={autosave.error ?? actions.error} />

<style>
  .controls {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }

  .turn {
    display: flex;
    align-items: center;
    gap: var(--space-2);
  }

  .round {
    flex: 1;
    font-weight: 600;
    font-variant-numeric: tabular-nums;
  }

  ol {
    display: flex;
    flex-direction: column;
    gap: var(--space-0);
    margin: 0 calc(-1 * var(--space-1));
    padding: 0;
    list-style: none;
  }
</style>
