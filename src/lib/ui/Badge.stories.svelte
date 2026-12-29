<!--
  Stories for Badge.
-->
<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import Badge from "./Badge.svelte";

  const { Story } = defineMeta({
    title: "Components/Badge",
    component: Badge,
  });
</script>

<Story name="Default">
  {#snippet template()}<Badge>Missing</Badge>{/snippet}
</Story>
