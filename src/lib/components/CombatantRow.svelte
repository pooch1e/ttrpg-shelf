<!--
  CombatantRow — one line of the initiative order: a score that can be typed or
  rolled, a name, and tools to settle ties or leave the encounter.
-->
<script lang="ts">
  import RowTools from "#lib/components/RowTools.svelte";
  import { roll } from "#lib/dice.ts";
  import { TextField } from "#lib/ui/index.ts";

  interface Props {
    name: string;
    score: number | null;
    /** Whether it's this combatant's turn. */
    current: boolean;
    canMoveUp: boolean;
    canMoveDown: boolean;
    onscore: (score: number | null) => void;
    onmove: (step: -1 | 1) => void;
    onremove: () => void;
  }

  let { name, score, current, canMoveUp, canMoveDown, onscore, onmove, onremove }: Props = $props();

  const uid = $props.id();
  /** What's being typed. The list only re-sorts once it's finished. */
  let draft = $state<string | null>(null);
  let error = $state<string | null>(null);

  /** Dice notation covers plain numbers too, so "18", "-2" and "d20+3" all work. */
  function commit() {
    if (draft === null) return;
    const text = draft.trim();
    const result = text ? roll(text) : null;
    error = result && !result.ok ? result.error : null;
    if (error) return;
    draft = null;
    onscore(result?.ok ? result.value.total : null);
  }
</script>

<li class:current aria-current={current ? "step" : undefined}>
  <TextField
    label={`Initiative for ${name}`}
    placeholder="–"
    autocomplete="off"
    spellcheck="false"
    invalid={error !== null}
    aria-describedby={error ? `${uid}-error` : undefined}
    bind:value={() => draft ?? String(score ?? ""), (text) => (draft = text)}
    onblur={commit}
    onkeydown={(event) => event.key === "Enter" && commit()}
  />
  <span class="name" title={name}>{name}</span>
  <RowTools label={name} {canMoveUp} {canMoveDown} {onmove} {onremove} />
  {#if error}<p id={`${uid}-error`}>{error}</p>{/if}
</li>

<style>
  li {
    display: grid;
    grid-template-columns: 56px minmax(0, 1fr) auto;
    align-items: center;
    gap: var(--space-1) var(--space-2);
    padding: var(--space-1);
    border-radius: var(--radius-m);
  }

  .current {
    background: var(--accent-soft);
  }

  .name {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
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
