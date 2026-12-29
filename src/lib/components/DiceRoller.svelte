<!--
  DiceRoller — a floating panel for rolling dice from anywhere in the app:
  quick buttons for common dice, advantage and disadvantage, free-form
  notation, the latest result with its breakdown, and a short history where
  any past roll can be rolled again.
-->
<script lang="ts">
  import X from "@lucide/svelte/icons/x";
  import { roll, type Roll } from "$lib/dice";
  import { closeDicePanel, dicePanel } from "$lib/dice-panel.svelte";
  import { Button, IconButton, SectionHeading, TextField } from "$lib/ui";
  import { pop } from "$lib/ui/motion";

  const HISTORY_KEY = "shelf.diceHistory";
  const HISTORY_LIMIT = 20;
  const QUICK_DICE = [4, 6, 8, 10, 12, 20, 100];

  let input = $state("");
  let error = $state<string | null>(null);
  let history = $state<Roll[]>(loadHistory());
  let inputEl = $state<HTMLInputElement>();

  let latest = $derived(history[0]);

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
  }

  function submit(event: SubmitEvent) {
    event.preventDefault();
    rollExpression(input);
  }

  function clearHistory() {
    history = [];
    saveHistory();
  }

  function onPanelKeydown(event: KeyboardEvent) {
    if (event.key === "Escape") {
      event.stopPropagation();
      closeDicePanel();
    }
  }

  $effect(() => {
    if (dicePanel.open) inputEl?.focus();
  });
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

{#if dicePanel.open}
  <div
    class="roller"
    aria-label="Dice roller"
    role="dialog"
    tabindex="-1"
    onkeydown={onPanelKeydown}
    in:pop={{ animate: dicePanel.animate }}
    out:pop={{ animate: dicePanel.animate, duration: 100 }}
  >
    <header>
      <h2>Dice</h2>
      <IconButton icon={X} label="Close dice roller" size="small" onclick={() => closeDicePanel({ animate: true })} />
    </header>

    <div class="result" aria-live="polite">
      {#if latest}
        <div class="total">{latest.total}</div>
        <div class="expression">{latest.expression}</div>
        <div class="parts">{@render breakdown(latest)}</div>
      {:else}
        <div class="expression">Pick a die or type a roll.</div>
      {/if}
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
{/if}

<style>
  /* Bottom-left sits over the sidebar or outline, which keeps the library's
     inspector and the reader's page and zoom controls uncovered. */
  .roller {
    position: fixed;
    bottom: var(--space-3);
    left: var(--space-3);
    z-index: var(--layer-panel);
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    width: 300px;
    max-height: calc(100vh - 2 * var(--space-3) - var(--bar-height));
    padding: var(--space-3) var(--space-4) var(--space-4);
    overflow-y: auto;
    border-radius: var(--radius-m);
    background: var(--bg-pop);
    box-shadow: var(--shadow-pop);
    transform-origin: bottom left;
  }

  .roller:focus-visible {
    box-shadow: var(--shadow-pop);
  }

  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }

  h2 {
    margin: 0;
    font-family: var(--font-title);
    font-size: var(--fs-medium);
    font-weight: 600;
  }

  .result {
    display: flex;
    flex-direction: column;
    flex: none;
    align-items: center;
    justify-content: center;
    gap: var(--space-0);
    min-height: 96px;
    padding: var(--space-2);
    border-radius: var(--radius-m);
    background: var(--hover);
    text-align: center;
  }

  .total {
    font-family: var(--font-title);
    font-size: var(--fs-display);
    font-weight: 600;
    line-height: 1;
    font-variant-numeric: tabular-nums;
  }

  .expression {
    color: var(--text-2);
    font-size: var(--fs-smaller);
  }

  .parts {
    font-variant-numeric: tabular-nums;
    overflow-wrap: anywhere;
  }

  .op {
    margin: 0 var(--space-1);
    color: var(--text-2);
  }

  .dropped {
    color: var(--text-2);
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
