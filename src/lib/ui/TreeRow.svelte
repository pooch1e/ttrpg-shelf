<!--
  TreeRow — one line of a sidebar list or tree: an optional collapse arrow, a
  label, a count, and tools that take the count's place on hover or focus.
  `current` marks the open view; `pressed` makes the row a filter toggle.
-->
<script lang="ts">
  import ChevronDown from "@lucide/svelte/icons/chevron-down";
  import type { Snippet } from "svelte";

  interface Props {
    label: string;
    onselect: () => void;
    count?: number;
    depth?: number;
    current?: boolean;
    pressed?: boolean;
    disabled?: boolean;
    /** Leave out when the row has nothing nested inside it. */
    expanded?: boolean;
    ontoggle?: () => void;
    tools?: Snippet;
  }

  let {
    label,
    onselect,
    count,
    depth = 0,
    current = false,
    pressed,
    disabled = false,
    expanded,
    ontoggle,
    tools,
  }: Props = $props();
</script>

<div class="row" class:current class:pressed class:disabled style:--depth={depth}>
  {#each { length: depth }, level}
    <span class="guide" style:--level={level}></span>
  {/each}
  {#if expanded !== undefined}
    <button
      type="button"
      class="arrow"
      class:collapsed={!expanded}
      aria-expanded={expanded}
      aria-label={`${expanded ? "Collapse" : "Expand"} ${label}`}
      onclick={ontoggle}
    >
      <ChevronDown size={12} strokeWidth={3} aria-hidden="true" />
    </button>
  {/if}
  <button
    type="button"
    class="label"
    aria-current={current ? "page" : undefined}
    aria-pressed={pressed}
    title={label}
    {disabled}
    onclick={onselect}>{label}</button
  >
  {#if tools}<span class="tools">{@render tools()}</span>{/if}
  {#if count !== undefined}<span class="count">{count}</span>{/if}
</div>

<style>
  .row {
    position: relative;
    display: flex;
    align-items: center;
    height: var(--row-height);
    margin-bottom: var(--space-0);
    padding-right: var(--space-2);
    padding-left: calc(var(--space-5) + var(--depth) * var(--row-indent));
    border-radius: var(--radius-m);
    color: var(--text-2);
  }

  .row:not(.disabled):is(:hover, :focus-within),
  .current {
    background: var(--hover);
    color: var(--text);
  }

  .pressed,
  .row.pressed:is(:hover, :focus-within) {
    background: var(--accent-soft);
    color: var(--accent-text);
  }

  .row:has(.label:focus-visible) {
    box-shadow: var(--focus-ring-inset);
  }

  .guide {
    position: absolute;
    top: calc(-1 * var(--space-0));
    bottom: 0;
    left: calc(15px + var(--level) * var(--row-indent));
    width: 1px;
    background: var(--line-strong);
  }

  button {
    border: none;
    background: none;
    cursor: pointer;
  }

  .arrow {
    position: absolute;
    left: calc(6px + var(--depth) * var(--row-indent));
    display: grid;
    place-items: center;
    width: 18px;
    height: 100%;
    padding: 0;
    border-radius: var(--radius-s);
    color: var(--text-3);
  }

  .arrow :global(svg) {
    transition: transform var(--duration-chevron) var(--ease-out);
  }

  .collapsed :global(svg) {
    transform: rotate(-90deg);
  }

  .label {
    flex: 1;
    min-width: 0;
    height: 100%;
    padding: 0;
    overflow: hidden;
    text-align: left;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .label:focus-visible {
    box-shadow: none;
  }

  .label:disabled {
    cursor: default;
  }

  .count {
    padding-left: var(--space-2);
    font-size: var(--fs-smaller);
    font-variant-numeric: tabular-nums;
  }

  .tools {
    display: flex;
    margin-right: -4px;
    opacity: 0;
    position: absolute;
    right: var(--space-2);
  }

  .row:is(:hover, :focus-within) .tools {
    position: static;
    opacity: 1;
  }

  .row:is(:hover, :focus-within) .tools + .count {
    display: none;
  }

  @media (prefers-reduced-motion: reduce) {
    .arrow :global(svg) {
      transition: none;
    }
  }
</style>
