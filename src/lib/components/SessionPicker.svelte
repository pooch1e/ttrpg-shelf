<!--
  SessionPicker — chooses one of a campaign's sessions, or none in
  particular, and adds, edits and deletes them.
-->
<script lang="ts">
  import Pencil from "@lucide/svelte/icons/pencil";
  import Plus from "@lucide/svelte/icons/plus";
  import Trash from "@lucide/svelte/icons/trash";
  import { createActionRunner } from "#lib/actions.svelte.ts";
  import { createSession, deleteSession, listSessions, updateSession, type Session, type SessionDetails } from "#lib/api.ts";
  import { forgetSession } from "#lib/assistant/forget.ts";
  import SessionForm from "#lib/components/SessionForm.svelte";
  import { confirmDelete } from "#lib/confirm-delete.ts";
  import { restoreFocus } from "#lib/focus.ts";
  import { deleteSessionQuestion, nextSession, sessionLabel } from "#lib/sessions.ts";
  import { Callout, ControlRow, IconButton, Select } from "#lib/ui/index.ts";

  interface Props {
    campaignId: number;
    sessions: Session[];
    /** Null when none is chosen. */
    chosenId: number | null;
    /** What the menu calls choosing none. */
    noneLabel?: string;
    /** Loads the sessions again and shows this one. Called after choosing, saving or deleting. */
    onchange: (chosenId: number | null) => Promise<void>;
  }

  let { campaignId, sessions, chosenId, noneLabel = "All sessions", onchange }: Props = $props();

  let openForm = $state<"new" | "edit" | null>(null);
  let container = $state<HTMLElement>();
  let chosenSession = $derived(sessions.find((session) => session.id === chosenId));

  const actions = createActionRunner();

  function closeForm() {
    openForm = null;
    void restoreFocus(container);
  }

  const addSession = (details: SessionDetails) =>
    actions.run(async () => {
      await onchange(await createSession(campaignId, details));
      closeForm();
    });

  const editSession = ({ id }: Session, details: SessionDetails) =>
    actions.run(async () => {
      await updateSession(id, details);
      await onchange(id);
      closeForm();
    });

  const removeSession = () =>
    actions.run(async () => {
      // A transcript may have been added since these loaded, and this warning has to be right.
      const session = (await listSessions(campaignId)).find(({ id }) => id === chosenId);
      if (!session || !(await confirmDelete("session", deleteSessionQuestion(session)))) return;
      await deleteSession(session.id);
      forgetSession(session.id);
      await onchange(null);
      await restoreFocus(container);
    });
</script>

{#if actions.error}<Callout alert>{actions.error}</Callout>{/if}

<div bind:this={container}>
  {#if openForm === "new"}
    <SessionForm details={nextSession(sessions)} saveLabel="Add session" onsave={addSession} oncancel={closeForm} />
  {:else if openForm === "edit" && chosenSession}
    {@const session = chosenSession}
    <SessionForm
      details={session}
      saveLabel="Save"
      onsave={(details) => editSession(session, details)}
      oncancel={closeForm}
    />
  {:else}
    <ControlRow>
      <Select
        label="Session"
        options={[
          { value: "", label: noneLabel },
          ...sessions.map((session) => ({ value: String(session.id), label: sessionLabel(session) })),
        ]}
        bind:value={() => String(chosenId ?? ""), (value) => onchange(Number(value) || null)}
      />
      <IconButton icon={Plus} size="small" label="New session" onclick={() => (openForm = "new")} />
      <IconButton
        icon={Pencil}
        size="small"
        label="Edit session"
        disabled={!chosenSession}
        onclick={() => (openForm = "edit")}
      />
      <IconButton icon={Trash} size="small" label="Delete session" disabled={!chosenSession} onclick={removeSession} />
    </ControlRow>
  {/if}
</div>
