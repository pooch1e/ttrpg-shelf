<!--
  StatList — a character's stats as rows of a label and a value, which can be
  added, reordered and removed. Enter in any field adds the next stat, so a
  whole block can be typed in one go.
-->
<script lang="ts">
  import Plus from "@lucide/svelte/icons/plus";
  import { tick } from "svelte";
  import type { Stat } from "#lib/api.ts";
  import RowTools from "#lib/components/RowTools.svelte";
  import { restoreFocus } from "#lib/focus.ts";
  import { canStep, moveByStep } from "#lib/reorder.ts";
  import { Button, SectionHeading, TextField } from "#lib/ui/index.ts";

  interface Props {
    stats: Stat[];
    /** Called after every change, including each keystroke. */
    onedit: () => void;
  }

  let { stats = $bindable(), onedit }: Props = $props();
  let list = $state<HTMLElement>();

  function replaceStats(changedStats: Stat[]) {
    stats = changedStats;
    onedit();
  }

  async function addStat() {
    replaceStats([...stats, { label: "", value: "" }]);
    await tick();
    list?.querySelector<HTMLElement>("li:last-child input")?.focus();
  }

  function removeStat(index: number) {
    replaceStats(stats.toSpliced(index, 1));
    void restoreFocus(list);
  }

  function onkeydown(event: KeyboardEvent) {
    if (event.key === "Enter" && event.target instanceof HTMLInputElement) void addStat();
  }
</script>

<SectionHeading>
  Stats
  {#snippet action()}<Button variant="ghost" icon={Plus} onclick={addStat}>Stat</Button>{/snippet}
</SectionHeading>

{#if stats.length > 0}
  <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
  <ul bind:this={list} {onkeydown}>
    {#each stats as stat, index (stat)}
      {@const position = index + 1}
      {@const name = stat.label || `stat ${position}`}
      <li>
        <TextField label={`Label of stat ${position}`} placeholder="Label" bind:value={stat.label} oninput={onedit} />
        <TextField label={`Value of ${name}`} placeholder="Value" bind:value={stat.value} oninput={onedit} />
        <RowTools
          label={name}
          canMoveUp={canStep(stats, index, -1)}
          canMoveDown={canStep(stats, index, 1)}
          onmove={(step) => replaceStats(moveByStep(stats, index, step))}
          onremove={() => removeStat(index)}
        />
      </li>
    {/each}
  </ul>
{/if}

<style>
  ul {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li {
    display: grid;
    grid-template-columns: minmax(0, 3fr) minmax(0, 2fr) auto;
    align-items: center;
    gap: var(--space-1);
  }
</style>
