<!--
  DiceRoller — a module for rolling dice from anywhere in the app: quick
  buttons for common dice, advantage and disadvantage, and free-form notation,
  with the latest result above and a short history below.
-->
<script lang="ts">
  import { onMount } from "svelte";
  import { prefersReducedMotion } from "svelte/motion";
  import DiceHistory from "#lib/components/DiceHistory.svelte";
  import DiceResult from "#lib/components/DiceResult.svelte";
  import { addToHistory, loadHistory, saveHistory } from "#lib/dice-history.ts";
  import { roll, type Roll } from "#lib/dice.ts";
  import { trayDice } from "#lib/dice-3d.ts";
  import { Button, TextField } from "#lib/ui/index.ts";

  const QUICK_DICE = [4, 6, 8, 10, 12, 20, 100];

  let notation = $state("");
  let error = $state<string | null>(null);
  let history = $state<Roll[]>(loadHistory());
  let isRolling = $state(false);
  let rollCount = $state(0);
  let notationInput = $state<HTMLInputElement>();

  let latest = $derived(history.at(0));
  let hasTray = $derived(latest !== undefined && trayDice(latest).shown.length > 0);

  function rollExpression(expression: string) {
    const result = roll(expression);
    if (!result.ok) {
      error = result.error;
      return;
    }
    error = null;
    history = addToHistory(history, result.value);
    saveHistory(history);
    rollCount++;
    isRolling = hasTray && !prefersReducedMotion.current;
  }

  function submit(event: SubmitEvent) {
    event.preventDefault();
    rollExpression(notation);
  }

  function clearHistory() {
    history = [];
    isRolling = false;
    saveHistory(history);
    // The Clear button goes with the history. Without this, Escape would stop closing the sheet.
    notationInput?.focus();
  }

  onMount(() => notationInput?.focus());
</script>

<div class="roller">
  <DiceResult roll={latest} {rollCount} {hasTray} {isRolling} onsettle={() => (isRolling = false)} />

  <div class="quick">
    {#each QUICK_DICE as sides (sides)}
      <Button onclick={() => rollExpression(`d${sides}`)}>d{sides}</Button>
    {/each}
    <Button title="2d20, keep highest" onclick={() => rollExpression("2d20kh1")}>Adv</Button>
    <Button title="2d20, keep lowest" onclick={() => rollExpression("2d20kl1")}>Dis</Button>
  </div>

  <form onsubmit={submit}>
    <TextField
      label="Dice to roll"
      bind:element={notationInput}
      bind:value={notation}
      placeholder="2d6+3, 4d6kh3, d%"
      invalid={error !== null}
      aria-describedby={error ? "dice-error" : undefined}
      autocomplete="off"
      spellcheck="false"
    />
    <Button variant="primary" type="submit">Roll</Button>
  </form>
  {#if error}
    <p id="dice-error" class="error">{error}</p>
  {/if}

  {#if history.length > 1}
    <DiceHistory rolls={history.slice(1)} onrollagain={rollExpression} onclear={clearHistory} />
  {/if}
</div>

<style>
  .roller {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }

  .quick {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: var(--space-1);
  }

  form {
    display: flex;
    gap: var(--space-2);
  }

  form > :global(:first-child) {
    flex: 1;
  }

  .error {
    margin: calc(-1 * var(--space-2)) 0 0;
    color: var(--danger-text);
    font-size: var(--fs-smaller);
  }
</style>
