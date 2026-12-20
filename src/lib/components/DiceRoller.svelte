<!--
  DiceRoller — a floating panel for rolling dice from anywhere in the app:
  quick buttons for common dice, advantage and disadvantage, free-form
  notation, the latest result with its breakdown, and a short history where
  any past roll can be rolled again.
-->
<script lang="ts">
  import { roll, type Roll } from "$lib/dice";
  import { dicePanel } from "$lib/dice-panel.svelte";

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
      dicePanel.open = false;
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
  <div class="roller" aria-label="Dice roller" role="dialog" tabindex="-1" onkeydown={onPanelKeydown}>
    <header>
      <h2>Dice</h2>
      <button class="close" aria-label="Close dice roller" onclick={() => (dicePanel.open = false)}>×</button>
    </header>

    <div class="result" aria-live="polite">
      {#if latest}
        <div class="total">{latest.total}</div>
        <div class="expression">{latest.expression}</div>
        <div class="parts">{@render breakdown(latest)}</div>
      {:else}
        <div class="placeholder">Pick a die or type a roll.</div>
      {/if}
    </div>

    <div class="quick">
      {#each QUICK_DICE as sides (sides)}
        <button onclick={() => rollExpression(`d${sides}`)}>d{sides}</button>
      {/each}
      <button title="2d20, keep highest" onclick={() => rollExpression("2d20kh1")}>Adv</button>
      <button title="2d20, keep lowest" onclick={() => rollExpression("2d20kl1")}>Dis</button>
    </div>

    <form onsubmit={submit}>
      <input
        bind:this={inputEl}
        bind:value={input}
        placeholder="2d6+3, 4d6kh3, d%"
        aria-label="Dice to roll"
        aria-invalid={error != null}
        aria-describedby={error ? "dice-error" : undefined}
        autocomplete="off"
        spellcheck="false"
      />
      <button class="primary" type="submit">Roll</button>
    </form>
    {#if error}
      <p id="dice-error" class="error">{error}</p>
    {/if}

    {#if history.length > 1}
      <div class="history-head">
        <h3>Recent</h3>
        <button class="link" onclick={clearHistory}>Clear</button>
      </div>
      <ol class="history">
        {#each history.slice(1) as past, i (i)}
          <li>
            <button title="Roll again" onclick={() => rollExpression(past.expression)}>
              <span class="past-expression">{past.expression}</span>
              <span class="past-total">{past.total}</span>
            </button>
          </li>
        {/each}
      </ol>
    {/if}
  </div>
{/if}

<style>
  /* Bottom-left sits over the sidebar or outline, which keeps the library's
     inspector and the reader's page and zoom controls uncovered. */
  .roller {
    position: fixed;
    left: var(--space-3);
    bottom: var(--space-3);
    z-index: 20;
    width: 300px;
    max-height: calc(100vh - 2 * var(--space-3) - 56px);
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    padding: var(--space-3) var(--space-4) var(--space-4);
    overflow-y: auto;
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: 10px;
    box-shadow: 0 12px 32px rgb(0 0 0 / 0.18);
  }

  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }

  h2 {
    margin: 0;
    font: 600 16px var(--font-title);
  }

  h3 {
    margin: 0;
    font-size: 11px;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    color: var(--text-muted);
  }

  .close {
    border: none;
    background: none;
    padding: 0 var(--space-1);
    min-height: 0;
    font-size: 18px;
    line-height: 1;
    color: var(--text-muted);
  }

  .result {
    min-height: 88px;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 2px;
    padding: var(--space-2);
    background: var(--surface-2);
    border-radius: var(--radius);
    text-align: center;
  }

  .total {
    font: 600 40px/1 var(--font-title);
    font-variant-numeric: tabular-nums;
  }

  .expression {
    font-size: 12px;
    color: var(--text-muted);
  }

  .parts {
    font-size: 13px;
    font-variant-numeric: tabular-nums;
    overflow-wrap: anywhere;
  }

  .op {
    margin: 0 4px;
    color: var(--text-muted);
  }

  .dropped {
    text-decoration: line-through;
    color: var(--text-muted);
  }

  .placeholder {
    color: var(--text-muted);
  }

  .quick {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: var(--space-1);
  }

  .quick button {
    padding: var(--space-1);
    font-variant-numeric: tabular-nums;
  }

  form {
    display: flex;
    gap: var(--space-2);
  }

  form input {
    flex: 1;
    min-width: 0;
  }

  .error {
    margin: calc(-1 * var(--space-2)) 0 0;
    font-size: 12px;
    color: var(--danger);
  }

  .history-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }

  .link {
    border: none;
    background: none;
    padding: 0;
    min-height: 0;
    font-size: 12px;
    color: var(--accent);
  }

  .history {
    list-style: none;
    margin: calc(-1 * var(--space-2)) 0 0;
    padding: 0;
  }

  .history button {
    width: 100%;
    display: flex;
    justify-content: space-between;
    gap: var(--space-2);
    border: none;
    background: none;
    min-height: 26px;
    padding: 2px var(--space-2);
    text-align: left;
  }

  .past-expression {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    color: var(--text-muted);
  }

  .past-total {
    font-weight: 600;
    font-variant-numeric: tabular-nums;
  }
</style>
