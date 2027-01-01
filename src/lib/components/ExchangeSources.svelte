<!--
  ExchangeSources — what went with a question, in one line that opens to show
  every title.
-->
<script lang="ts">
  import type { Sources } from "#lib/api.ts";
  import { listSources, summariseSources } from "#lib/assistant/sources.ts";

  let { sources }: { sources: Sources } = $props();

  let lists = $derived(listSources(sources));
</script>

{#if lists.length > 0}
  <details>
    <summary>{summariseSources(sources)}</summary>
    {#each lists as { heading, titles } (heading)}
      <h4>{heading}</h4>
      <ul>
        {#each titles as title, index (index)}<li>{title}</li>{/each}
      </ul>
    {/each}
  </details>
{:else}
  <p>{summariseSources(sources)}</p>
{/if}

<style>
  details,
  p {
    margin: 0;
    color: var(--text-2);
    font-size: var(--fs-smaller);
    overflow-wrap: anywhere;
  }

  summary {
    border-radius: var(--radius-s);
    cursor: pointer;
  }

  summary:hover {
    color: var(--text);
  }

  h4 {
    margin: var(--space-2) 0 0;
    font-size: inherit;
    font-weight: 500;
  }

  ul {
    margin: 0;
    padding-left: var(--space-4);
  }
</style>
