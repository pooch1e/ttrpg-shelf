<!--
  Root layout — loads the global design tokens and base styles for every view.
-->
<script lang="ts">
  import "../app.css";

  let { children } = $props();
</script>

{@render children()}
