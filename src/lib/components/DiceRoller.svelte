<!--
  DiceRoller — a module for rolling dice from anywhere in the app: quick
  buttons for common dice, advantage and disadvantage, free-form
  notation, the latest result with its breakdown, and a short history where
  any past roll can be rolled again. The dice
  spin on a dark stage, in either theme, before the result shows.
-->
<script lang="ts">
  import { onMount } from "svelte";
  import { prefersReducedMotion } from "svelte/motion";
  import DiceTray from "#lib/components/DiceTray.svelte";
  import { roll, type Roll } from "#lib/dice.ts";
  import { trayDice } from "#lib/dice-3d.ts";
  import { Button, SectionHeading, TextField } from "#lib/ui/index.ts";

  const HISTORY_KEY = "shelf.diceHistory";
  const HISTORY_LIMIT = 20;
  const QUICK_DICE = [4, 6, 8, 10, 12, 20, 100];

  let input = $state("");
  let error = $state<string | null>(null);
  let history = $state<Roll[]>(loadHistory());
  let inputEl = $state<HTMLInputElement>();

  let latest = $derived(history[0]);
  let hasTray = $derived(latest != null && trayDice(latest).shown.length > 0);
  let rolling = $state(false);
  let rollCount = $state(0);

  function loadHistory(): Roll[] {
    try {
      const saved = JSON.parse(localStorage.getItem(HISTORY_KEY) ?? "[]");
      return Array.isArray(saved) ? saved.filter(isRoll).slice(0, HISTORY_LIMIT) : [];
    } catch {
      return [];
    }
  }

  /** Saved history is untrusted: an older or hand-edited entry must not break rendering. */
  function isRoll(value: unknown): value is Roll {
    const r = value as Roll;
    return (
      typeof r?.total === "number" &&
      typeof r.expression === "string" &&
      Array.isArray(r.terms) &&
      r.terms.every((t) => t?.term && Array.isArray(t.dice))
    );
  }

  function saveHistory() {
    try {
      localStorage.setItem(HISTORY_KEY, JSON.stringify(history));
    } catch {
      // Losing history between launches is harmless.
    }
  }

  function rollExpression(expression: string) {
    const result = roll(expression);
    if (!result.ok) {
      error = result.error;
      return;
    }
    error = null;
    history = [result.value, ...history].slice(0, HISTORY_LIMIT);
    saveHistory();
    rollCount++;
    rolling = hasTray && !prefersReducedMotion.current;
  }

  function submit(event: SubmitEvent) {
    event.preventDefault();
    rollExpression(input);
  }

  function clearHistory() {
    history = [];
    rolling = false;
    saveHistory();
  }

  onMount(() => inputEl?.focus());
</script>

{#snippet breakdown(result: Roll)}
  {#each result.terms as part, i (i)}
    {#if i > 0 || part.term.sign === -1}
      <span class="op">{part.term.sign === -1 ? "−" : "+"}</span>
    {/if}
    {#if part.term.kind === "constant"}
      <span>{part.term.value}</span>
    {:else}
      <span class="dice"
        >[{#each part.dice as die, j (j)}{#if j > 0},
          {/if}<span class:dropped={!die.kept}>{die.value}</span>{/each}]</span
      >
    {/if}
  {/each}
{/snippet}

<div class="roller">
  <div class="result">
    {#if hasTray}
      {#key rollCount}
        <DiceTray roll={latest} animate={rolling} onsettle={() => (rolling = false)} />
      {/key}
    {/if}
    <div class="outcome" class:below-tray={hasTray} aria-live="polite">
      {#if !latest}
        <div class="expression">Pick a die or type a roll.</div>
      {:else if !rolling}
        <div class="total">{latest.total}</div>
        <div class="expression">{latest.expression}</div>
        <div class="parts">{@render breakdown(latest)}</div>
      {/if}
    </div>
  </div>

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
      bind:element={inputEl}
      bind:value={input}
      placeholder="2d6+3, 4d6kh3, d%"
      invalid={error != null}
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
    <div>
      <SectionHeading>
        Recent
        {#snippet action()}<Button variant="ghost" onclick={clearHistory}>Clear</Button>{/snippet}
      </SectionHeading>
      <ol class="history">
        {#each history.slice(1) as past, i (i)}
          <li>
            <button type="button" title="Roll again" onclick={() => rollExpression(past.expression)}>
              <span class="past-expression">{past.expression}</span>
              <span class="past-total">{past.total}</span>
            </button>
          </li>
        {/each}
      </ol>
    </div>
  {/if}
</div>

<style>
  .roller {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }

  .result {
    display: flex;
    flex-direction: column;
    flex: none;
    align-items: center;
    justify-content: center;
    gap: var(--space-1);
    min-height: 270px;
    padding: var(--space-2);
    border: 1px solid var(--stage-line);
    border-radius: var(--radius-m);
    outline: 1px solid color-mix(in oklab, var(--stage-line), transparent 65%);
    outline-offset: -5px;
    background: radial-gradient(circle at 50% 35%, var(--stage-bg), var(--stage-bg-deep) 85%);
    color: var(--stage-text);
    text-align: center;
  }

  .outcome {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: var(--space-0);
  }

  .below-tray {
    width: 100%;
    min-height: 96px;
  }

  .below-tray::before {
    width: 70%;
    height: 1px;
    margin-bottom: var(--space-2);
    background: linear-gradient(to right, transparent, var(--stage-line), transparent);
    content: "";
  }

  .total {
    font-family: var(--font-numeral);
    font-size: var(--fs-display);
    font-weight: 600;
    line-height: 1;
    font-variant-numeric: tabular-nums;
  }

  .expression {
    color: var(--stage-text-2);
    font-size: var(--fs-smaller);
  }

  .parts {
    font-variant-numeric: tabular-nums;
    overflow-wrap: anywhere;
  }

  .op {
    margin: 0 var(--space-1);
    color: var(--stage-text-2);
  }

  .dropped {
    color: var(--stage-text-2);
    text-decoration: line-through;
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

  .history {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .history button {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-2);
    width: 100%;
    height: var(--row-height);
    padding: 0 var(--space-2);
    border: none;
    border-radius: var(--radius-m);
    background: none;
    text-align: left;
    cursor: pointer;
  }

  .history button:hover {
    background: var(--hover);
  }

  .history button:focus-visible {
    box-shadow: var(--focus-ring-inset);
  }

  .past-expression {
    min-width: 0;
    overflow: hidden;
    color: var(--text-2);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .past-total {
    font-weight: 600;
    font-variant-numeric: tabular-nums;
  }
</style>
