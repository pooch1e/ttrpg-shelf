<!--
  Stories for InitiativeTracker.
-->
<script module lang="ts">
  import { defineMeta } from "@storybook/sveltekit";
  import { EMPTY_ENCOUNTER } from "#lib/initiative.ts";
  import { mockBackend } from "../../stories/backend";
  import { characters, encounter } from "../../stories/fixtures";
  import * as worstCase from "../../stories/worst-case";
  import InitiativeTracker from "./InitiativeTracker.svelte";

  const { Story } = defineMeta({
    title: "Screens/InitiativeTracker",
    component: InitiativeTracker,
    // It takes focus on mount, which would scroll a page showing every story.
    tags: ["!autodocs"],
    args: { campaignId: 1, characters },
  });
</script>

<Story name="Round 2, with a tie" beforeEach={() => mockBackend()}>
  {#snippet template(args)}<div style="width: 268px"><InitiativeTracker {...args} /></div>{/snippet}
</Story>
<Story name="Not started" beforeEach={() => mockBackend({ encounter: { ...encounter, round: 0, turnId: null } })}>
  {#snippet template(args)}<div style="width: 268px"><InitiativeTracker {...args} /></div>{/snippet}
</Story>
<Story name="Empty" beforeEach={() => mockBackend({ encounter: EMPTY_ENCOUNTER })}>
  {#snippet template(args)}<div style="width: 268px"><InitiativeTracker {...args} /></div>{/snippet}
</Story>
<Story name="Worst case" args={{ characters: worstCase.characters }} beforeEach={() => mockBackend(worstCase)}>
  {#snippet template(args)}<div style="width: 268px"><InitiativeTracker {...args} /></div>{/snippet}
</Story>
