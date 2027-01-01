<!--
  TextArea — a box for longer text. It can be dragged taller, or `fill` makes
  it take whatever height is left in a column.
-->
<script lang="ts">
  import type { HTMLTextareaAttributes } from "svelte/elements";

  interface Props extends HTMLTextareaAttributes {
    /** Always required: placeholders disappear and aren't a label. */
    label: string;
    value?: string;
    fill?: boolean;
    /** The box itself, for focusing it from outside. */
    element?: HTMLTextAreaElement;
  }

  let { label, value = $bindable(""), fill = false, element = $bindable(), ...rest }: Props = $props();
</script>

<textarea aria-label={label} rows={4} {...rest} class:fill bind:value bind:this={element}></textarea>

<style>
  textarea {
    display: block;
    width: 100%;
    min-height: calc(2 * var(--control-height));
    margin: 0;
    padding: 6px var(--space-2);
    border: none;
    border-radius: var(--radius-m);
    background: var(--bg-field);
    box-shadow: inset 0 0 0 1px var(--line);
    color: var(--text);
    font: inherit;
    line-height: 1.5;
    resize: vertical;
  }

  .fill {
    flex: 1;
    resize: none;
  }

  textarea:hover {
    box-shadow: inset 0 0 0 1px var(--line-strong);
  }

  textarea:focus-visible {
    box-shadow: var(--focus-ring-inset);
  }

  textarea::placeholder {
    color: var(--text-3);
    opacity: 1;
  }

  textarea:disabled {
    opacity: 0.5;
  }
</style>
