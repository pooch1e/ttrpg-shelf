<!--
  DiceHistory — earlier rolls, each of which can be rolled again.
-->
<script lang="ts">
  import type { Roll } from "#lib/dice.ts";
  import { Button, SectionHeading } from "#lib/ui/index.ts";

  interface Props {
    rolls: Roll[];
    onrollagain: (expression: string) => void;
    onclear: () => void;
  }

  let { rolls, onrollagain, onclear }: Props = $props();
</script>

<div>
  <SectionHeading>
    Recent
    {#snippet action()}<Button variant="ghost" onclick={onclear}>Clear</Button>{/snippet}
  </SectionHeading>
  <ol>
    {#each rolls as { expression, total }, index (index)}
      <li>
        <button type="button" title="Roll again" onclick={() => onrollagain(expression)}>
          <span class="expression">{expression}</span>
          <span class="total">{total}</span>
        </button>
      </li>
    {/each}
  </ol>
</div>

<style>
  ol {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  button {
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

  button:hover {
    background: var(--hover);
  }

  button:focus-visible {
    box-shadow: var(--focus-ring-inset);
  }

  .expression {
    min-width: 0;
    overflow: hidden;
    color: var(--text-2);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .total {
    font-weight: 600;
    font-variant-numeric: tabular-nums;
  }
</style>
