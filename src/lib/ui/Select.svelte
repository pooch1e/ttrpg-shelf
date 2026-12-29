<!--
  Select — a native select in Shelf's style, so keyboard and system menus keep
  working. `quiet` drops the fill for controls that sit in a toolbar.
-->
<script lang="ts" generics="T extends string">
  import ChevronsUpDown from "@lucide/svelte/icons/chevrons-up-down";
  import type { HTMLSelectAttributes } from "svelte/elements";

  interface Props extends Omit<HTMLSelectAttributes, "value"> {
    label: string;
    options: { value: T; label: string }[];
    value?: T;
    quiet?: boolean;
  }

  let { label, options, value = $bindable(), quiet = false, ...rest }: Props = $props();
</script>

<span class="select" class:quiet>
  <select aria-label={label} {...rest} bind:value>
    {#each options as option (option.value)}
      <option value={option.value}>{option.label}</option>
    {/each}
  </select>
  <ChevronsUpDown size={13} aria-hidden="true" />
</span>

<style>
  .select {
    position: relative;
    display: flex;
    align-items: center;
    min-width: 0;
  }

  select {
    width: 100%;
    height: var(--control-height);
    padding: 0 var(--space-5) 0 10px;
    border: none;
    border-radius: var(--radius-m);
    background: var(--btn-bg);
    text-overflow: ellipsis;
    appearance: none;
    cursor: pointer;
  }

  select:hover {
    background: var(--btn-hover);
  }

  .select :global(svg) {
    position: absolute;
    right: 7px;
    color: var(--text-2);
    pointer-events: none;
  }

  .quiet {
    display: inline-flex;
  }

  .quiet select {
    height: var(--icon-button-height);
    background: none;
    color: var(--text-2);
    font-size: var(--fs-smaller);
  }

  .quiet select:hover {
    background: var(--hover);
    color: var(--text);
  }
</style>
