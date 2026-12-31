<!--
  Root layout — loads the global design tokens and base styles, and puts every
  view inside the module frame, so an open module stays open while moving
  between the library and the reader.
-->
<script lang="ts">
  import "../app.css";
  import ModuleFrame from "#lib/components/ModuleFrame.svelte";
  import { syncWindowTheme } from "#lib/theme.svelte.ts";
  import { onMount } from "svelte";

  let { children } = $props();

  onMount(syncWindowTheme);
</script>

<ModuleFrame>{@render children()}</ModuleFrame>
