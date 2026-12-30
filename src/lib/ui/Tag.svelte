<!--
  Tag — a small label on a book. Tags take a steady colour from their name;
  `plain` is for collections, which have none. `partial` marks a label only
  some of the selected books carry. Pass `onremove` to add a remove button.
-->
<script lang="ts">
  import X from "@lucide/svelte/icons/x";
  import { tagColour, type TagColour } from "#lib/tag-colour.ts";

  interface Props {
    name: string;
    plain?: boolean;
    partial?: boolean;
    /** Extra text after the name, such as "2/5". */
    detail?: string;
    size?: "medium" | "small";
    /** Overrides the colour worked out from the name. */
    colour?: TagColour;
    onremove?: () => void;
    removeLabel?: string;
  }

  let {
    name,
    plain = false,
    partial = false,
    detail,
    size = "medium",
    colour = tagColour(name),
    onremove,
    removeLabel = `Remove ${name}`,
  }: Props = $props();

  let style = $derived(
    plain || partial ? undefined : `background: var(--tag-${colour}-bg); color: var(--tag-${colour}-text)`,
  );
</script>

<span class="tag {size}" class:plain class:partial {style}>
  <span class="text">{plain ? "" : "#"}{name}{detail ? ` (${detail})` : ""}</span>
  {#if onremove}
    <button type="button" aria-label={removeLabel} title={removeLabel} onclick={onremove}>
      <X size={12} strokeWidth={2.5} aria-hidden="true" />
    </button>
  {/if}
</span>

<style>
  .tag {
    display: inline-flex;
    align-items: center;
    gap: 3px;
    max-width: 100%;
    min-height: 20px;
    padding: 0 7px;
    border-radius: var(--radius-s);
    font-size: var(--fs-small);
    line-height: 1.2;
  }

  .small {
    flex: none;
    min-height: 18px;
    padding: 0 6px;
    font-size: var(--fs-smaller);
  }

  .plain {
    box-shadow: inset 0 0 0 1px var(--line-strong);
    color: var(--text-2);
  }

  .partial {
    outline: 1px dashed var(--line-check);
    outline-offset: -1px;
    box-shadow: none;
    color: var(--text-2);
  }

  .text {
    min-width: 0;
    overflow-wrap: anywhere;
  }

  button {
    display: grid;
    flex: none;
    place-items: center;
    width: 16px;
    height: 16px;
    margin-right: -4px;
    padding: 0;
    border: none;
    border-radius: 3px;
    background: none;
    cursor: pointer;
  }

  button:hover {
    background: var(--hover);
  }
</style>
