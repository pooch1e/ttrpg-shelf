<!--
  InitiativeTracker — runs the campaign's encounter: who's in it, their order,
  whose turn it is and the round. It's saved after every change, so it's still
  there after opening another module or restarting.
-->
<script lang="ts">
  import Dices from "@lucide/svelte/icons/dices";
  import Plus from "@lucide/svelte/icons/plus";
  import Users from "@lucide/svelte/icons/users";
  import { confirm } from "@tauri-apps/plugin-dialog";
  import { onMount } from "svelte";
  import { errorMessage, getEncounter, saveEncounter, type Character, type Combatant, type Encounter } from "#lib/api.ts";
  import { UNNAMED } from "#lib/characters.ts";
  import CombatantRow from "#lib/components/CombatantRow.svelte";
  import { roll } from "#lib/dice.ts";
  import { restoreFocus } from "#lib/focus.ts";
  import { EMPTY, add, canMove, move, nextTurn, remove, rollMissing, setScore } from "#lib/initiative.ts";
  import { createSaver, savesFinished } from "#lib/saver.ts";
  import { Button, Callout, EmptyState, TextField } from "#lib/ui/index.ts";

  let { campaignId, characters }: { campaignId: number; characters: Character[] } = $props();

  let encounter = $state.raw<Encounter | null>(null);
  let newName = $state("");
  let dice = $state("d20");
  let diceError = $state<string | null>(null);
  let error = $state<string | null>(null);
  let controls = $state<HTMLElement>();

  let absent = $derived(characters.filter((c) => !encounter?.combatants.some((x) => x.characterId === c.id)));
  let unscored = $derived(encounter?.combatants.some((c) => c.score === null) ?? false);

  const save = createSaver(
    (next: Encounter) => saveEncounter(campaignId, next),
    (err) => (error = err === null ? null : `The encounter isn't saved: ${errorMessage(err)}`),
  );

  function update(change: (encounter: Encounter) => Encounter) {
    if (!encounter) return;
    encounter = change(encounter);
    save(encounter);
  }

  /** A character's current name, in case it changed after they joined. */
  function nameOf({ name, characterId }: Combatant): string {
    const character = characters.find((c) => c.id === characterId);
    return character ? character.name || UNNAMED : name;
  }

  const addParty = () =>
    update((e) =>
      absent.reduce((all, c) => add(all, { name: c.name || UNNAMED, score: null, characterId: c.id }), e),
    );

  function addQuick(event: SubmitEvent) {
    event.preventDefault();
    const name = newName.trim();
    if (!name) return;
    update((e) => add(e, { name, score: null, characterId: null }));
    newName = "";
  }

  function rollForMissing(event: SubmitEvent) {
    event.preventDefault();
    const check = roll(dice);
    diceError = check.ok ? null : check.error;
    if (!check.ok) return;
    update((e) =>
      rollMissing(e, () => {
        const result = roll(dice);
        return result.ok ? result.value.total : 0;
      }),
    );
  }

  function leave(id: number) {
    update((e) => remove(e, id));
    void restoreFocus(controls);
  }

  async function end() {
    try {
      const message = "End this encounter? The order, turn and round will be cleared.";
      if (!(await confirm(message, { title: "End encounter", kind: "warning", okLabel: "End" }))) return;
      update(() => EMPTY);
      await restoreFocus(controls);
    } catch (err) {
      error = errorMessage(err);
    }
  }

  onMount(async () => {
    try {
      await savesFinished();
      encounter = await getEncounter(campaignId);
      await restoreFocus(controls);
    } catch (err) {
      error = errorMessage(err);
    }
  });
</script>

{#if error}<Callout alert>{error}</Callout>{/if}

{#if encounter}
  {@const fight = encounter}
  <div class="controls" bind:this={controls}>
    {#if fight.combatants.length > 0}
      <div class="row">
        <Button variant="primary" onclick={() => update(nextTurn)}>{fight.turnId === null ? "Start" : "Next turn"}</Button>
        <span class="round" aria-live="polite">{fight.turnId === null ? "" : `Round ${fight.round}`}</span>
        <Button variant="ghost" onclick={end}>End</Button>
      </div>
    {/if}
    <form class="row" onsubmit={addQuick}>
      <TextField label="Name of someone to add" placeholder="Add an NPC or monster" autocomplete="off" bind:value={newName} />
      <Button icon={Plus} type="submit">Add</Button>
    </form>
    {#if absent.length > 0}
      <Button icon={Users} onclick={addParty}>{absent.length === characters.length ? "Add the party" : "Add the rest of the party"}</Button>
    {/if}
  </div>

  {#if fight.combatants.length > 0}
    <ol>
      {#each fight.combatants as combatant (combatant.id)}
        {@const { id, score } = combatant}
        <CombatantRow
          name={nameOf(combatant)}
          {score}
          current={id === fight.turnId}
          canMoveUp={canMove(fight, id, -1)}
          canMoveDown={canMove(fight, id, 1)}
          onscore={(next) => update((e) => setScore(e, id, next))}
          onmove={(step) => update((e) => move(e, id, step))}
          onremove={() => leave(id)}
        />
      {/each}
    </ol>
    <form class="row" onsubmit={rollForMissing}>
      <TextField
        label="Dice for initiative"
        autocomplete="off"
        spellcheck="false"
        invalid={diceError !== null}
        aria-describedby={diceError ? "initiative-dice-error" : undefined}
        bind:value={dice}
      />
      <Button icon={Dices} type="submit" disabled={!unscored}>Roll missing</Button>
    </form>
    {#if diceError}<p id="initiative-dice-error" class="error">{diceError}</p>{/if}
    <p class="hint">Scores can be numbers or dice, like d20+2. Ties can be moved up and down.</p>
  {:else}
    <EmptyState>Nobody's in the encounter yet.</EmptyState>
  {/if}
{/if}

<style>
  .controls {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }

  .row {
    display: flex;
    align-items: center;
    gap: var(--space-2);
  }

  form > :global(:first-child) {
    flex: 1;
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

  .error,
  .hint {
    margin: 0;
    font-size: var(--fs-smaller);
  }

  .error {
    color: var(--danger-text);
  }

  .hint {
    color: var(--text-2);
  }
</style>
