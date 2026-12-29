<!--
  Stories for the design tokens.
-->
<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import Tokens from "./Tokens.svelte";

  const { Story } = defineMeta({ title: "Design system/Tokens", component: Tokens, tags: ["!autodocs"] });
</script>

<Story name="All tokens" />
