<!--
  RollMissingForm — rolls initiative for everyone without a score, with dice
  that suit the game being played.
-->
<script lang="ts">
  import Dices from "@lucide/svelte/icons/dices";
  import { parse, roll } from "#lib/dice.ts";
  import { Button, ControlRow, TextField } from "#lib/ui/index.ts";

  interface Props {
    /** False once everyone has a score. */
    isNeeded: boolean;
    /** Gets a function that rolls the chosen dice once each time it's called. */
    onroll: (rollScore: () => number) => void;
  }

  let { isNeeded, onroll }: Props = $props();

  const componentId = $props.id();
  let notation = $state("d20");
  let error = $state<string | null>(null);

  function rollScore(): number {
    const result = roll(notation);
    if (!result.ok) throw new Error(result.error);
    return result.value.total;
  }

  function submit(event: SubmitEvent) {
    event.preventDefault();
    const parsed = parse(notation);
    error = parsed.ok ? null : parsed.error;
    if (parsed.ok) onroll(rollScore);
  }
</script>

<form onsubmit={submit}>
  <ControlRow>
    <TextField
      label="Dice for initiative"
      autocomplete="off"
      spellcheck="false"
      invalid={error !== null}
      aria-describedby={error ? `${componentId}-error` : undefined}
      bind:value={notation}
    />
    <Button icon={Dices} type="submit" disabled={!isNeeded}>Roll missing</Button>
  </ControlRow>
</form>
{#if error}<p id={`${componentId}-error`} class="error">{error}</p>{/if}
<p class="hint">Scores can be numbers or dice, like d20+2. Ties can be moved up and down.</p>

<style>
  p {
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
