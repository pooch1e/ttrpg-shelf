<!--
  Button — a labelled action. `primary` is for the one main action in a view,
  `danger` for destructive ones, and `ghost` for quiet ones beside other
  controls. Takes any native button attribute.
-->
<script lang="ts">
  import type { Snippet } from "svelte";
  import type { HTMLButtonAttributes } from "svelte/elements";
  import type { Icon } from "./icon";

  interface Props extends HTMLButtonAttributes {
    variant?: "default" | "primary" | "danger" | "ghost";
    /** A Lucide icon shown before the label. */
    icon?: Icon;
    children: Snippet;
  }

  let { variant = "default", icon: Glyph, type = "button", children, ...rest }: Props = $props();
</script>

<button {type} {...rest} class="button {variant}">
  {#if Glyph}<Glyph size={16} aria-hidden="true" />{/if}
  {@render children()}
</button>

<style>
  .button {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 6px;
    height: var(--control-height);
    padding: 0 var(--space-3);
    border: none;
    border-radius: var(--radius-m);
    background: var(--btn-bg);
    white-space: nowrap;
    cursor: pointer;
    transition:
      background var(--duration-colour) ease,
      transform var(--duration-press) var(--ease-out);
  }

  .button :global(svg) {
    flex: none;
  }

  .button:hover {
    background: var(--btn-hover);
  }

  .button:active {
    background: var(--btn-active);
    transform: scale(0.97);
  }

  .primary {
    background: var(--accent);
    color: var(--on-accent);
  }

  .primary:hover {
    background: var(--accent-hover);
  }

  .primary:active {
    background: var(--accent-active);
  }

  .danger {
    background: var(--danger-soft);
    color: var(--danger-text);
  }

  .danger:is(:hover, :active) {
    background: var(--danger-soft-hover);
  }

  .ghost {
    background: none;
    color: var(--text-2);
  }

  .ghost:is(:hover, :active) {
    background: var(--hover);
    color: var(--text);
  }

  .button:disabled {
    opacity: 0.5;
    pointer-events: none;
  }

  @media (prefers-reduced-motion: reduce) {
    .button:active {
      transform: none;
    }
  }
</style>
