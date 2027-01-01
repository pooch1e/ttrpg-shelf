<!--
  SectionList — a character's titled blocks of text, such as an inventory or
  backstory, which can be added, reordered and removed.
-->
<script lang="ts">
  import Plus from "@lucide/svelte/icons/plus";
  import { tick } from "svelte";
  import { createActionRunner } from "#lib/actions.svelte.ts";
  import type { Section } from "#lib/api.ts";
  import RowTools from "#lib/components/RowTools.svelte";
  import { confirmDelete } from "#lib/confirm-delete.ts";
  import { restoreFocus } from "#lib/focus.ts";
  import { canStep, moveByStep } from "#lib/reorder.ts";
  import { Button, Callout, ControlRow, SectionHeading, TextArea, TextField } from "#lib/ui/index.ts";

  interface Props {
    sections: Section[];
    /** Called after every change, including each keystroke. */
    onedit: () => void;
  }

  let { sections = $bindable(), onedit }: Props = $props();
  let list = $state<HTMLElement>();

  const actions = createActionRunner();

  function replaceSections(changedSections: Section[]) {
    sections = changedSections;
    onedit();
  }

  async function addSection() {
    replaceSections([...sections, { title: "", body: "" }]);
    await tick();
    list?.querySelector<HTMLElement>("li:last-child input")?.focus();
  }

  const removeSection = (index: number) =>
    actions.run(async () => {
      const { title, body } = sections[index];
      const question = `Delete the section “${title || "Untitled"}” and its text? This can't be undone.`;
      if (body && !(await confirmDelete("section", question))) return;
      replaceSections(sections.toSpliced(index, 1));
      await restoreFocus(list);
    });
</script>

<SectionHeading>
  Sections
  {#snippet action()}<Button variant="ghost" icon={Plus} onclick={addSection}>Section</Button>{/snippet}
</SectionHeading>

{#if actions.error}<Callout alert>{actions.error}</Callout>{/if}

{#if sections.length > 0}
  <ul bind:this={list}>
    {#each sections as section, index (section)}
      {@const position = index + 1}
      {@const name = section.title || `section ${position}`}
      <li>
        <ControlRow>
          <TextField
            label={`Title of section ${position}`}
            placeholder="Inventory, backstory…"
            bind:value={section.title}
            oninput={onedit}
          />
          <RowTools
            label={name}
            canMoveUp={canStep(sections, index, -1)}
            canMoveDown={canStep(sections, index, 1)}
            onmove={(step) => replaceSections(moveByStep(sections, index, step))}
            onremove={() => removeSection(index)}
          />
        </ControlRow>
        <TextArea label={`Text of ${name}`} bind:value={section.body} oninput={onedit} />
      </li>
    {/each}
  </ul>
{/if}

<style>
  ul {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    margin: 0 0 var(--space-2);
    padding: 0;
    list-style: none;
  }

  li {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
  }
</style>
