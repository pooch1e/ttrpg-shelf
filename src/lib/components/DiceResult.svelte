<!--
  DiceResult — the latest roll on a dark stage, in either theme: its dice spin
  and land, then the total shows with its breakdown.
-->
<script lang="ts">
  import DiceTray from "#lib/components/DiceTray.svelte";
  import type { Roll } from "#lib/dice.ts";

  interface Props {
    /** Left out before the first roll. */
    roll?: Roll;
    /** Changes with every roll, so the same result twice still spins twice. */
    rollCount: number;
    /** False for a roll without dice the tray can draw. */
    hasTray: boolean;
    /** The total stays hidden while the dice spin. */
    isRolling: boolean;
    onsettle: () => void;
  }

  let { roll, rollCount, hasTray, isRolling, onsettle }: Props = $props();
</script>

{#snippet breakdown({ terms }: Roll)}
  {#each terms as { term, dice }, index (index)}
    {#if index > 0 || term.sign === -1}
      <span class="op">{term.sign === -1 ? "−" : "+"}</span>
    {/if}
    {#if term.kind === "constant"}
      <span>{term.value}</span>
    {:else}
      <span class="dice"
        >[{#each dice as die, dieIndex (dieIndex)}{#if dieIndex > 0},
          {/if}<span class:dropped={!die.kept}>{die.value}</span>{/each}]</span
      >
    {/if}
  {/each}
{/snippet}

<div class="result">
  {#if roll && hasTray}
    {#key rollCount}
      <DiceTray {roll} animate={isRolling} {onsettle} />
    {/key}
  {/if}
  <div class="outcome" class:below-tray={hasTray} aria-live="polite">
    {#if !roll}
      <div class="expression">Pick a die or type a roll.</div>
    {:else if !isRolling}
      <div class="total">{roll.total}</div>
      <div class="expression">{roll.expression}</div>
      <div class="parts">{@render breakdown(roll)}</div>
    {/if}
  </div>
</div>

<style>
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
</style>
