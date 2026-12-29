<!--
  Root layout — loads the global design tokens and base styles, and hosts the
  dice roller (toggled with ⌘D) so it stays open, with its history, while
  moving between the library and the reader.
-->
<script lang="ts">
  import "../app.css";
  import DiceRoller from "$lib/components/DiceRoller.svelte";
  import { toggleDicePanel } from "$lib/dice-panel.svelte";
  import { syncWindowTheme } from "$lib/theme.svelte";
  import { onMount } from "svelte";

  let { children } = $props();

  onMount(syncWindowTheme);

  function onKeydown(event: KeyboardEvent) {
    // ⌘ only: on macOS, Ctrl+D is "delete forward" in text fields.
    if (event.metaKey && !event.shiftKey && event.key.toLowerCase() === "d") {
      event.preventDefault();
      toggleDicePanel();
    }
  }
</script>

<svelte:window onkeydown={onKeydown} />

{@render children()}

<DiceRoller />
