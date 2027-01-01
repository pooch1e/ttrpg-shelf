<!--
  CombatantRow — one line of the initiative order: a score that can be typed or
  rolled, a name, and tools to settle ties or leave the encounter.
-->
<script lang="ts">
  import RowTools from "#lib/components/RowTools.svelte";
  import { roll } from "#lib/dice.ts";
  import type { Step } from "#lib/reorder.ts";
  import { TextField } from "#lib/ui/index.ts";

  interface Props {
    name: string;
    score: number | null;
    /** Whether it's this combatant's turn. */
    isCurrent: boolean;
    canMoveUp: boolean;
    canMoveDown: boolean;
    onscore: (score: number | null) => void;
    onmove: (step: Step) => void;
    onremove: () => void;
  }

  let { name, score, isCurrent, canMoveUp, canMoveDown, onscore, onmove, onremove }: Props = $props();

  const componentId = $props.id();
  /** What's being typed. The list only re-sorts once it's finished. */
  let typedScore = $state<string | null>(null);
  let error = $state<string | null>(null);

  /** Dice notation covers plain numbers too, so "18", "-2" and "d20+3" all work. */
  function finishTyping() {
    if (typedScore === null) return;
    const notation = typedScore.trim();
    const result = notation ? roll(notation) : null;
    error = result && !result.ok ? result.error : null;
    if (error) return;
    typedScore = null;
    onscore(result?.ok ? result.value.total : null);
  }
</script>

<li class:current={isCurrent} aria-current={isCurrent ? "step" : undefined}>
  <TextField
    label={`Initiative for ${name}`}
    placeholder="–"
    autocomplete="off"
    spellcheck="false"
    invalid={error !== null}
    aria-describedby={error ? `${componentId}-error` : undefined}
    bind:value={() => typedScore ?? String(score ?? ""), (text) => (typedScore = text)}
    onblur={finishTyping}
    onkeydown={(event) => event.key === "Enter" && finishTyping()}
  />
  <span class="name" title={name}>{name}</span>
  <RowTools label={name} {canMoveUp} {canMoveDown} {onmove} {onremove} />
  {#if error}<p id={`${componentId}-error`}>{error}</p>{/if}
</li>

<style>
  li {
    display: grid;
    grid-template-columns: 56px minmax(0, 1fr) auto;
    align-items: center;
    gap: var(--space-1) var(--space-2);
    padding: var(--space-1);
    border-radius: var(--radius-m);
    font-variant-numeric: tabular-nums;
  }

  .current {
    background: var(--accent-soft);
  }

  /* Two lines, because similar names often differ only at the end: "Glass wolf, scarred". */
  .name {
    display: -webkit-box;
    overflow: hidden;
    line-height: var(--lh-tight);
    overflow-wrap: anywhere;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 2;
    line-clamp: 2;
  }

  .current .name {
    color: var(--accent-text);
    font-weight: 600;
  }

  p {
    grid-column: 1 / -1;
    margin: 0;
    color: var(--danger-text);
    font-size: var(--fs-smaller);
  }
</style>
