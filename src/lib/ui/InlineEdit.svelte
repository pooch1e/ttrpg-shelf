<!--
  InlineEdit — names or renames something in place of its row. Enter or
  clicking away saves; Escape, or an empty name, cancels.
-->
<script lang="ts">
  interface Props {
    label: string;
    value?: string;
    depth?: number;
    oncommit: (value: string) => void;
    oncancel: () => void;
  }

  let { label, value = "", depth = 0, oncommit, oncancel }: Props = $props();
  // Removing a focused input also blurs it, which would save a second time.
  let done = false;

  function finish(input: HTMLInputElement, save: boolean) {
    if (done) return;
    done = true;
    const name = input.value.trim();
    if (save && name) oncommit(name);
    else oncancel();
  }

  function onkeydown(event: KeyboardEvent & { currentTarget: HTMLInputElement }) {
    if (event.key !== "Enter" && event.key !== "Escape") return;
    event.stopPropagation();
    finish(event.currentTarget, event.key === "Enter");
  }

  function selectAll(node: HTMLInputElement) {
    node.focus();
    node.select();
  }
</script>

<input
  aria-label={label}
  {value}
  style:--depth={depth}
  {onkeydown}
  onblur={(event) => finish(event.currentTarget, true)}
  use:selectAll
/>

<style>
  input {
    display: block;
    width: 100%;
    height: var(--row-height);
    margin-bottom: var(--space-0);
    padding: 0 var(--space-2) 0 calc(var(--space-5) + var(--depth) * var(--row-indent));
    border: none;
    border-radius: var(--radius-m);
    background: var(--bg-field);
    box-shadow: var(--focus-ring-inset);
  }

  input:focus-visible {
    box-shadow: var(--focus-ring-inset);
  }
</style>
