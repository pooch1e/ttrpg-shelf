<!--
  ChatExchange — one question and its reply, as plain text. What you can do
  with the reply goes below it.
-->
<script lang="ts">
  import type { Snippet } from "svelte";

  interface Props {
    question: string;
    reply: string;
    children: Snippet;
  }

  let { question, reply, children }: Props = $props();
</script>

<article>
  <h3>You</h3>
  <p class="question">{question}</p>
  <h3>Assistant</h3>
  {#if reply}<p>{reply}</p>{/if}
  {@render children()}
</article>

<style>
  article {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
  }

  h3 {
    margin: 0;
    color: var(--text-2);
    font-size: var(--fs-smaller);
    font-weight: 500;
  }

  p {
    margin: 0;
    line-height: 1.5;
    overflow-wrap: anywhere;
    white-space: pre-wrap;
  }

  .question {
    margin-bottom: var(--space-1);
    padding: 6px var(--space-2);
    border-radius: var(--radius-m);
    background: var(--hover);
  }
</style>
