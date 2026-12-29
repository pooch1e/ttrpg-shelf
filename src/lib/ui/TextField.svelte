<!--
  TextField — a single-line text input, optionally with a leading icon or the
  rounded search shape. Set `invalid` and point aria-describedby at the message
  when the value can't be used.
-->
<script lang="ts">
  import type { HTMLInputAttributes } from "svelte/elements";
  import type { Icon } from "./icon";

  interface Props extends HTMLInputAttributes {
    /** Always required: placeholders disappear and aren't a label. */
    label: string;
    value?: string;
    icon?: Icon;
    shape?: "default" | "search";
    invalid?: boolean;
    /** The input itself, for focusing it from outside. */
    element?: HTMLInputElement;
  }

  let {
    label,
    value = $bindable(""),
    icon: Glyph,
    shape = "default",
    invalid = false,
    element = $bindable(),
    ...rest
  }: Props = $props();
</script>

<span class="field {shape}" class:invalid>
  {#if Glyph}<Glyph size={16} aria-hidden="true" />{/if}
  <input aria-label={label} aria-invalid={invalid || undefined} {...rest} bind:value bind:this={element} />
</span>

<style>
  .field {
    display: flex;
    align-items: center;
    gap: 6px;
    min-width: 0;
    height: var(--control-height);
    padding: 0 var(--space-2);
    border-radius: var(--radius-m);
    background: var(--bg-field);
    box-shadow: inset 0 0 0 1px var(--line);
    color: var(--text-2);
  }

  .search {
    border-radius: var(--radius-full);
  }

  .field :global(svg) {
    flex: none;
  }

  .field:hover {
    box-shadow: inset 0 0 0 1px var(--line-strong);
  }

  .field:focus-within {
    box-shadow: var(--focus-ring-inset);
  }

  .invalid,
  .invalid:focus-within {
    box-shadow:
      inset 0 0 0 1px var(--danger-text),
      0 0 0 1px var(--danger-text);
  }

  input {
    flex: 1;
    width: 100%;
    min-width: 0;
    height: 100%;
    padding: 0;
    border: none;
    background: none;
    color: var(--text);
    text-align: inherit;
  }

  input::placeholder {
    color: var(--text-3);
    opacity: 1;
  }

  input:focus-visible {
    box-shadow: none;
  }

  input:disabled {
    opacity: 0.5;
  }
</style>
