<!--
  Switch — turns one thing on or off straight away. It's a native checkbox
  underneath; use Checkbox for picking items from a list.
-->
<script lang="ts">
  import type { HTMLInputAttributes } from "svelte/elements";

  interface Props extends Omit<HTMLInputAttributes, "type" | "role"> {
    label: string;
    checked?: boolean;
  }

  let { label, checked = false, ...rest }: Props = $props();
</script>

<input type="checkbox" role="switch" aria-label={label} {...rest} {checked} />

<style>
  input {
    display: block;
    flex: none;
    width: 28px;
    height: 16px;
    padding: 3px;
    border-radius: var(--radius-full);
    box-shadow: inset 0 0 0 1px var(--line-check);
    appearance: none;
    cursor: pointer;
  }

  input::before {
    content: "";
    display: block;
    width: 10px;
    height: 10px;
    border-radius: var(--radius-full);
    background: var(--line-check);
    transition: transform var(--duration-press) var(--ease-out);
  }

  input:hover {
    box-shadow: inset 0 0 0 1px var(--text-2);
  }

  input:checked {
    background: var(--accent);
    box-shadow: none;
  }

  input:checked::before {
    background: var(--on-accent);
    transform: translateX(12px);
  }

  input:focus-visible {
    box-shadow: var(--focus-ring);
  }

  input:disabled {
    opacity: 0.4;
    pointer-events: none;
  }

  @media (prefers-reduced-motion: reduce) {
    input::before {
      transition: none;
    }
  }
</style>
