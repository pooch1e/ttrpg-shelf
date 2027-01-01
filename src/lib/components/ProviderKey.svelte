<!--
  ProviderKey — adds, tests, replaces and removes the key for one provider. A
  saved key is never shown again, because the app can't read it back here.
-->
<script lang="ts">
  import { onMount, untrack } from "svelte";
  import type { Provider } from "#lib/assistant/providers.ts";
  import { createProviderKey } from "#lib/assistant/provider-key.svelte.ts";
  import { restoreFocus } from "#lib/focus.ts";
  import { Button, ControlRow, TextField } from "#lib/ui/index.ts";
  import AssistantProblem from "#lib/components/AssistantProblem.svelte";

  let { provider, model }: { provider: Provider; model: string } = $props();

  const key = createProviderKey(untrack(() => provider));
  let typedKey = $state("");
  let isReplacing = $state(false);
  let container = $state<HTMLElement>();

  let isBusy = $derived(key.state === "testing" || key.state === "loading");

  async function save(event: SubmitEvent) {
    event.preventDefault();
    if (!(await key.save(typedKey, model))) return;
    typedKey = "";
    isReplacing = false;
    await restoreFocus(container);
  }

  async function remove() {
    await key.remove();
    await restoreFocus(container);
  }

  function setReplacing(shouldReplace: boolean) {
    isReplacing = shouldReplace;
    typedKey = "";
    void restoreFocus(container);
  }

  onMount(() => void key.load());
</script>

<div class="key" bind:this={container}>
  {#if key.state === "missing" || isReplacing}
    <form onsubmit={save}>
      <TextField
        type="password"
        label={`${provider.name} key`}
        placeholder={`Paste your ${provider.name} key`}
        autocomplete="off"
        spellcheck="false"
        bind:value={typedKey}
      />
      <ControlRow>
        <Button type="submit" variant="primary" disabled={isBusy || typedKey.trim() === ""}>Save and test</Button>
        {#if isReplacing}<Button variant="ghost" onclick={() => setReplacing(false)}>Cancel</Button>{/if}
      </ControlRow>
    </form>
    <p><a href={provider.keyUrl} target="_blank" rel="noreferrer">Get a {provider.name} key</a></p>
  {:else if key.state !== "loading"}
    <p role="status">
      {#if key.state === "testing"}Testing the key…
      {:else if key.state === "works"}Connected to {provider.name}.
      {:else}A key for {provider.name} is saved.{/if}
    </p>
    <ControlRow>
      <Button onclick={() => key.test(model)} disabled={isBusy}>Test</Button>
      <Button variant="ghost" onclick={() => setReplacing(true)} disabled={isBusy}>Replace</Button>
      <Button variant="ghost" onclick={remove} disabled={isBusy}>Remove</Button>
    </ControlRow>
  {/if}
  {#if key.problem}<AssistantProblem problem={key.problem} {provider} />{/if}
</div>

<style>
  .key,
  form {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }

  p {
    margin: 0;
    font-size: var(--fs-smaller);
  }
</style>
