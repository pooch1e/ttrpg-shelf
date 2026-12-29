<!--
  Toast — brief news in the corner that hides itself after four seconds. The
  timer waits while the pointer is over it; a click dismisses it. Errors belong
  in a Callout, which stays put.
-->
<script lang="ts">
  import { rise } from "./motion";

  interface Props {
    message: string;
    onhide: () => void;
    /** Milliseconds before it hides. Use Infinity to keep it open. */
    duration?: number;
  }

  let { message, onhide, duration = 4000 }: Props = $props();
  let hovered = $state(false);

  $effect(() => {
    void message;
    if (hovered || !Number.isFinite(duration)) return;
    const timer = setTimeout(() => onhide(), duration);
    return () => clearTimeout(timer);
  });
</script>

<div class="slot" role="status">
  <button
    type="button"
    title="Dismiss"
    onclick={onhide}
    onpointerenter={() => (hovered = true)}
    onpointerleave={() => (hovered = false)}
    in:rise|global
    out:rise|global={{ duration: 150 }}>{message}</button
  >
</div>

<style>
  .slot {
    position: fixed;
    right: var(--space-4);
    bottom: var(--space-4);
    z-index: var(--layer-toast);
  }

  button {
    max-width: 300px;
    min-height: 34px;
    padding: var(--space-2) var(--space-3);
    border: none;
    border-radius: var(--radius-m);
    background: var(--toast-bg);
    box-shadow: 0 0 0 1px var(--toast-line);
    color: var(--toast-text);
    text-align: left;
    cursor: pointer;
  }

  button:focus-visible {
    box-shadow: var(--focus-ring);
  }
</style>
