<!--
  TagFilters — the sidebar's tags. Pressing one filters the books by it; with
  several pressed, books can need all of them or any. Each can also be renamed
  or deleted.
-->
<script lang="ts">
  import Pencil from "@lucide/svelte/icons/pencil";
  import X from "@lucide/svelte/icons/x";
  import type { Tag, TagMode } from "#lib/api.ts";
  import { IconButton, InlineEdit, SectionHeading, SegmentedControl, TreeRow } from "#lib/ui/index.ts";

  interface Props {
    tags: Tag[];
    /** Ids of the tags that are pressed. */
    selectedTags: number[];
    tagMode: TagMode;
    ontoggle: (id: number) => void;
    onmode: (mode: TagMode) => void;
    onrename: (id: number, name: string) => void;
    ondelete: (tag: Tag) => void;
  }

  let { tags, selectedTags, tagMode, ontoggle, onmode, onrename, ondelete }: Props = $props();

  const TAG_MODES: { value: TagMode; label: string }[] = [
    { value: "all", label: "All" },
    { value: "any", label: "Any" },
  ];

  let renamingId = $state<number | null>(null);

  function commitName(id: number, name: string) {
    renamingId = null;
    onrename(id, name);
  }
</script>

<SectionHeading>
  Tags
  {#snippet action()}
    {#if selectedTags.length > 1}
      <SegmentedControl label="Match tags" options={TAG_MODES} value={tagMode} onchange={onmode} />
    {/if}
  {/snippet}
</SectionHeading>
{#if tags.length === 0}
  <p class="hint">Select books and add tags in the panel on the right.</p>
{:else}
  <ul>
    {#each tags as tag (tag.id)}
      <li>
        {#if renamingId === tag.id}
          <InlineEdit
            label="Tag name"
            value={tag.name}
            oncommit={(name) => commitName(tag.id, name)}
            oncancel={() => (renamingId = null)}
          />
        {:else}
          <TreeRow
            label={`#${tag.name}`}
            count={tag.bookCount}
            pressed={selectedTags.includes(tag.id)}
            onselect={() => ontoggle(tag.id)}
          >
            {#snippet tools()}
              <IconButton
                icon={Pencil}
                size="small"
                label={`Rename tag ${tag.name}`}
                title="Rename"
                onclick={() => (renamingId = tag.id)}
              />
              <IconButton
                icon={X}
                size="small"
                label={`Delete tag ${tag.name}`}
                title="Delete"
                onclick={() => ondelete(tag)}
              />
            {/snippet}
          </TreeRow>
        {/if}
      </li>
    {/each}
  </ul>
{/if}
