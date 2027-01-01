<!--
  SessionForm — the number, date and optional title of a session, for adding
  one or editing it. Escape cancels.
-->
<script lang="ts">
  import { onMount, untrack } from "svelte";
  import type { SessionDetails } from "#lib/api.ts";
  import { Button, TextField } from "#lib/ui/index.ts";

  interface Props {
    details: SessionDetails;
    saveLabel: string;
    onsave: (details: SessionDetails) => void;
    oncancel: () => void;
  }

  let { details, saveLabel, onsave, oncancel }: Props = $props();

  let number = $state(untrack(() => String(details.number)));
  let date = $state(untrack(() => details.date));
  let title = $state(untrack(() => details.title));
  let titleInput = $state<HTMLInputElement>();

  function submit(event: SubmitEvent) {
    event.preventDefault();
    // A number input hands back a number, whatever TextField's type says.
    onsave({ number: Number(number), date, title: title.trim() });
  }

  function onkeydown(event: KeyboardEvent) {
    if (event.key !== "Escape") return;
    event.stopPropagation();
    oncancel();
  }

  onMount(() => titleInput?.focus());
</script>

<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
<form onsubmit={submit} {onkeydown}>
  <TextField label="Session number" type="number" min="0" max="9999" step="1" required bind:value={number} />
  <TextField label="Date played" type="date" required bind:value={date} />
  <div class="wide"><TextField label="Session title" placeholder="Title (optional)" bind:value={title} bind:element={titleInput} /></div>
  <div class="wide actions">
    <Button variant="ghost" onclick={oncancel}>Cancel</Button>
    <Button variant="primary" type="submit">{saveLabel}</Button>
  </div>
</form>

<style>
  form {
    display: grid;
    grid-template-columns: 72px minmax(0, 1fr);
    gap: var(--space-2);
  }

  .wide {
    grid-column: 1 / -1;
  }

  .actions {
    display: flex;
    justify-content: flex-end;
    gap: var(--space-2);
  }
</style>
