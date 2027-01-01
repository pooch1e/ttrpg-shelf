<!--
  AssistantProblem — what went wrong with the assistant, beside the button or
  link that would fix it. Pass only the remedies that make sense where it's
  shown: inside settings, for example, there's no button to open them.
-->
<script lang="ts">
  import type { Problem } from "#lib/assistant/problems.ts";
  import type { Provider } from "#lib/assistant/providers.ts";
  import { Button, Callout } from "#lib/ui/index.ts";

  interface Props {
    problem: Problem;
    provider: Pick<Provider, "name" | "billingUrl">;
    onretry?: () => void;
    onsettings?: () => void;
  }

  let { problem, provider, onretry, onsettings }: Props = $props();
</script>

<Callout alert>
  <p>{problem.text}</p>
  {#if problem.remedy === "billing"}
    <a href={provider.billingUrl} target="_blank" rel="noreferrer">Add credit to {provider.name}</a>
  {:else if problem.remedy === "settings" && onsettings}
    <Button onclick={onsettings}>Open settings</Button>
  {:else if problem.remedy === "retry" && onretry}
    <Button onclick={onretry}>Try again</Button>
  {/if}
</Callout>

<style>
  p {
    margin: 0 0 var(--space-1);
  }
</style>
