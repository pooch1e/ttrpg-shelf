<!--
  FolderList — the folders Shelf looks for books in, each of which can be
  removed. Long paths are cut at the start, because they differ at the end.
-->
<script lang="ts">
  import type { Root } from "#lib/api.ts";
  import { Button } from "#lib/ui/index.ts";

  interface Props {
    roots: Root[];
    /** Folders can't be removed during a scan. */
    isScanning: boolean;
    onremove: (id: number) => void;
  }

  let { roots, isScanning, onremove }: Props = $props();
</script>

<ul>
  {#each roots as { id, path } (id)}
    <li>
      <span class="path" title={path}><bdi dir="ltr">{path}</bdi></span>
      <Button variant="ghost" aria-label={`Remove ${path}`} onclick={() => onremove(id)} disabled={isScanning}>
        Remove
      </Button>
    </li>
  {/each}
</ul>

<style>
  ul {
    margin: 0;
    padding: var(--space-1);
    border-radius: var(--radius-m);
    background: var(--bg-side);
    list-style: none;
  }

  li {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    padding-left: var(--space-2);
  }

  .path {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    color: var(--text-2);
    text-align: left;
    text-overflow: ellipsis;
    white-space: nowrap;
    /* Puts the cut at the start. The path itself stays left to right, or its first slash moves to the end. */
    direction: rtl;
  }
</style>
