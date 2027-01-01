<!--
  NeedsKey — shows its content once the chosen provider has a key, and until
  then says what's missing and where to add it.
-->
<script lang="ts">
  import { onMount, type Snippet } from "svelte";
  import { createProviderKey } from "#lib/assistant/provider-key.svelte.ts";
  import { chosenProvider } from "#lib/assistant/provider-choice.svelte.ts";
  import AssistantProblem from "#lib/components/AssistantProblem.svelte";
  import { showModuleSettings } from "#lib/module-sheet.svelte.ts";
  import { Button } from "#lib/ui/index.ts";

  let { children }: { children: Snippet } = $props();

  // The provider can only change in settings, which replace this screen.
  const provider = chosenProvider();
  const key = createProviderKey(provider);

  const openSettings = () => showModuleSettings("assistant");

  onMount(() => void key.load());
</script>

{#if key.problem}
  <AssistantProblem problem={key.problem} {provider} onretry={key.load} onsettings={openSettings} />
{:else if key.state === "missing"}
  <div>
    <p>The assistant runs on {provider.name}, which needs a key from your {provider.company} account.</p>
    <Button variant="primary" onclick={openSettings}>Add a key</Button>
  </div>
{:else if key.state !== "loading"}
  {@render children()}
{/if}

<style>
  div {
    padding: var(--space-3);
    border-radius: var(--radius-m);
    background: var(--hover);
  }

  p {
    margin: 0 0 var(--space-2);
  }
</style>
