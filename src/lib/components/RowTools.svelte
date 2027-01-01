<!--
  RowTools — small buttons to move a row up or down, or remove it. Focus stays
  with the row as it moves, so the same button can be pressed again.
-->
<script lang="ts">
  import ArrowDown from "@lucide/svelte/icons/arrow-down";
  import ArrowUp from "@lucide/svelte/icons/arrow-up";
  import X from "@lucide/svelte/icons/x";
  import { tick } from "svelte";
  import { IconButton } from "#lib/ui/index.ts";

  interface Props {
    /** Names the row in each button's label. */
    label: string;
    canMoveUp: boolean;
    canMoveDown: boolean;
    onmove: (step: -1 | 1) => void;
    onremove: () => void;
  }

  let { label, canMoveUp, canMoveDown, onmove, onremove }: Props = $props();
  let tools: HTMLElement;

  async function move(step: -1 | 1) {
    onmove(step);
    await tick();
    const [up, down] = tools.querySelectorAll("button");
    const [pressed, other] = step === -1 ? [up, down] : [down, up];
    (pressed.disabled ? other : pressed).focus();
  }
</script>

<span class="tools" bind:this={tools}>
  <IconButton icon={ArrowUp} size="small" label={`Move ${label} up`} disabled={!canMoveUp} onclick={() => move(-1)} />
  <IconButton icon={ArrowDown} size="small" label={`Move ${label} down`} disabled={!canMoveDown} onclick={() => move(1)} />
  <IconButton icon={X} size="small" label={`Remove ${label}`} onclick={onremove} />
</span>

<style>
  .tools {
    display: flex;
    flex: none;
  }
</style>
