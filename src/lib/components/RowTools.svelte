<!--
  RowTools — small buttons to move a row up or down, or remove it. Focus stays
  with the row as it moves, so the same button can be pressed again.
-->
<script lang="ts">
  import ArrowDown from "@lucide/svelte/icons/arrow-down";
  import ArrowUp from "@lucide/svelte/icons/arrow-up";
  import X from "@lucide/svelte/icons/x";
  import { tick } from "svelte";
  import type { Step } from "#lib/reorder.ts";
  import { IconButton } from "#lib/ui/index.ts";

  interface Props {
    /** Names the row in each button's label. */
    label: string;
    canMoveUp: boolean;
    canMoveDown: boolean;
    onmove: (step: Step) => void;
    onremove: () => void;
  }

  let { label, canMoveUp, canMoveDown, onmove, onremove }: Props = $props();
  let tools: HTMLElement;

  async function move(step: Step) {
    onmove(step);
    await tick();
    const [upButton, downButton] = tools.querySelectorAll("button");
    const [pressedButton, otherButton] = step === -1 ? [upButton, downButton] : [downButton, upButton];
    (pressedButton.disabled ? otherButton : pressedButton).focus();
  }
</script>

<span class="tools" bind:this={tools}>
  <IconButton icon={ArrowUp} size="small" label={`Move ${label} up`} disabled={!canMoveUp} onclick={() => move(-1)} />
  <IconButton icon={ArrowDown} size="small" label={`Move ${label} down`} disabled={!canMoveDown} onclick={() => move(1)} />
  <span class="remove"><IconButton icon={X} size="small" label={`Remove ${label}`} onclick={onremove} /></span>
</span>

<style>
  .tools {
    display: flex;
    flex: none;
  }

  .remove {
    display: flex;
    /* Removing a row can't be undone, so it's kept clear of the arrows. */
    margin-left: var(--space-1);
  }
</style>
