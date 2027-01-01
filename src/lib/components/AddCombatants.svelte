<!--
  AddCombatants — puts people in the encounter: an NPC or monster by name, or
  whichever of the campaign's characters aren't in it yet.
-->
<script lang="ts">
  import Plus from "@lucide/svelte/icons/plus";
  import Users from "@lucide/svelte/icons/users";
  import { Button, ControlRow, TextField } from "#lib/ui/index.ts";

  interface Props {
    partySize: number;
    /** How many of the party aren't in the encounter. */
    absentCount: number;
    onaddname: (name: string) => void;
    onaddparty: () => void;
  }

  let { partySize, absentCount, onaddname, onaddparty }: Props = $props();
  let name = $state("");

  function submit(event: SubmitEvent) {
    event.preventDefault();
    if (!name.trim()) return;
    onaddname(name.trim());
    name = "";
  }
</script>

<form onsubmit={submit}>
  <ControlRow>
    <TextField label="Name of someone to add" placeholder="Add an NPC or monster" autocomplete="off" bind:value={name} />
    <Button icon={Plus} type="submit">Add</Button>
  </ControlRow>
</form>
{#if partySize > 0}
  <!-- Disabled rather than removed, so the order below doesn't jump under the pointer. -->
  <Button icon={Users} disabled={absentCount === 0} onclick={onaddparty}>
    {absentCount === partySize ? "Add the party" : "Add the rest of the party"}
  </Button>
{/if}
