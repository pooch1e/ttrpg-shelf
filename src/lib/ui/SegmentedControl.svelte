<!--
  SegmentedControl — picks one of two or three short options. It is one tab
  stop; the arrow keys move between options, as in any radio group.
-->
<script lang="ts" generics="T extends string">
  interface Props {
    label: string;
    options: { value: T; label: string }[];
    value: T;
    onchange: (value: T) => void;
  }

  let { label, options, value, onchange }: Props = $props();
  const STEPS: Record<string, number> = { ArrowRight: 1, ArrowDown: 1, ArrowLeft: -1, ArrowUp: -1 };

  function onkeydown(event: KeyboardEvent & { currentTarget: HTMLElement }) {
    const step = STEPS[event.key];
    if (!step) return;
    event.preventDefault();
    const current = options.findIndex((o) => o.value === value);
    const next = (current + step + options.length) % options.length;
    onchange(options[next].value);
    event.currentTarget.querySelectorAll("button")[next].focus();
  }
</script>

<div class="segmented" role="radiogroup" tabindex="-1" aria-label={label} {onkeydown}>
  {#each options as option (option.value)}
    <button
      type="button"
      role="radio"
      aria-checked={option.value === value}
      tabindex={option.value === value ? 0 : -1}
      onclick={() => onchange(option.value)}>{option.label}</button
    >
  {/each}
</div>

<style>
  .segmented {
    display: inline-flex;
    gap: var(--space-0);
    padding: var(--space-0);
    border-radius: 7px;
    background: var(--hover);
  }

  button {
    height: 20px;
    padding: 0 var(--space-2);
    border: none;
    border-radius: 5px;
    background: none;
    color: var(--text-2);
    font-size: var(--fs-smaller);
    line-height: 1;
    cursor: pointer;
  }

  button:hover {
    color: var(--text);
  }

  button[aria-checked="true"] {
    background: var(--bg-page);
    box-shadow: 0 0 0 1px var(--line-strong);
    color: var(--text);
  }

  button:focus-visible {
    box-shadow: var(--focus-ring);
  }
</style>
