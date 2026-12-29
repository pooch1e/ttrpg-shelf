<!--
  Stories for Callout.
-->
<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import Callout from "./Callout.svelte";

  const { Story } = defineMeta({
    title: "Components/Callout",
    component: Callout,
  });
</script>

<Story name="Default">
  {#snippet template()}
    <Callout>Couldn't reach /Volumes/Drive. Its books were left as they were.</Callout>
  {/snippet}
</Story>
