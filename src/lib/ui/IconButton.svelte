<!--
  IconButton — an action shown only as an icon. The label is required: it
  names the button for screen readers and doubles as the hover title.
-->
<script lang="ts">
  import type { HTMLButtonAttributes } from "svelte/elements";
  import type { Icon } from "./icon";

  interface Props extends HTMLButtonAttributes {
    icon: Icon;
    label: string;
    /** `small` fits inside rows and chips. */
    size?: "medium" | "small";
  }

  let { icon: Glyph, label, size = "medium", type = "button", title = label, ...rest }: Props = $props();
</script>

<button {type} {title} aria-label={label} {...rest} class="icon-button {size}">
  <Glyph size={size === "small" ? 14 : 16} aria-hidden="true" />
</button>

<style>
  .icon-button {
    display: inline-grid;
    flex: none;
    place-items: center;
    width: var(--icon-button-width);
    height: var(--icon-button-height);
    padding: 0;
    border: none;
    border-radius: var(--radius-m);
    background: none;
    color: var(--text-2);
    cursor: pointer;
    transition: transform var(--duration-press) var(--ease-out);
  }

  .small {
    width: 20px;
    height: 20px;
    border-radius: var(--radius-s);
  }

  .icon-button:hover {
    background: var(--hover);
    color: var(--text);
  }

  .icon-button:active {
    transform: scale(0.95);
  }

  .icon-button[aria-pressed="true"] {
    background: var(--accent-soft);
    color: var(--accent-text);
  }

  .icon-button:disabled {
    opacity: 0.4;
    pointer-events: none;
  }

  @media (prefers-reduced-motion: reduce) {
    .icon-button:active {
      transform: none;
    }
  }
</style>
