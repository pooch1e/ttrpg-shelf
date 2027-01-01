<!--
  AssistantSettings — chooses who runs the assistant and with which model, and
  says where the text goes before anyone adds a key.
-->
<script lang="ts">
  import { PROVIDERS } from "#lib/assistant/providers.ts";
  import { chooseModel, chooseProvider, chosenModel, chosenProvider } from "#lib/assistant/provider-choice.svelte.ts";
  import ProviderKey from "#lib/components/ProviderKey.svelte";
  import { Select } from "#lib/ui/index.ts";

  let provider = $derived(chosenProvider());
</script>

<div class="settings">
  <Select
    label="Provider"
    options={Object.values(PROVIDERS).map(({ id, name }) => ({ value: id, label: name }))}
    bind:value={() => provider.id, chooseProvider}
  />
  {#if provider.models.length > 1}
    <Select
      label="Model"
      options={provider.models.map(({ id, label }) => ({ value: id, label }))}
      bind:value={chosenModel, chooseModel}
    />
  {/if}
  <p>
    Your questions, campaign notes and transcripts go to {provider.company}. {provider.privacy} You pay {provider.company}
    for what you use.
  </p>
  {#key provider.id}<ProviderKey {provider} model={chosenModel()} />{/key}
</div>

<style>
  .settings {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }

  p {
    margin: 0;
    color: var(--text-2);
    font-size: var(--fs-smaller);
  }
</style>
