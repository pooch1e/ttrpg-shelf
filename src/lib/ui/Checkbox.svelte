<!--
  Checkbox — a native checkbox in Shelf's style, with a mixed state for
  "some of these are selected".
-->
<script lang="ts">
  import type { HTMLInputAttributes } from "svelte/elements";

  interface Props extends Omit<HTMLInputAttributes, "type"> {
    label: string;
    checked?: boolean;
    indeterminate?: boolean;
  }

  let { label, checked = false, indeterminate = false, ...rest }: Props = $props();
</script>

<input type="checkbox" aria-label={label} {...rest} {checked} {indeterminate} />

<style>
  input {
    display: block;
    flex: none;
    width: 16px;
    height: 16px;
    border-radius: var(--radius-s);
    box-shadow: inset 0 0 0 1px var(--line-check);
    appearance: none;
  }

  input:hover {
    box-shadow: inset 0 0 0 1px var(--text-2);
  }

  input:is(:checked, :indeterminate) {
    background: var(--accent);
    box-shadow: none;
  }

  input:is(:checked, :indeterminate)::before {
    content: "";
    display: block;
    width: 100%;
    height: 100%;
    background: var(--on-accent);
    clip-path: polygon(22% 50%, 14% 58%, 41% 84%, 87% 32%, 79% 24%, 41% 67%);
  }

  input:indeterminate::before {
    clip-path: inset(44% 22%);
  }

  input:focus-visible {
    box-shadow: var(--focus-ring);
  }
</style>
