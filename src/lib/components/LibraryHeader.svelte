<!--
  LibraryHeader — the bar above the books: what's being shown, the linked
  folders, and buttons to scan them or add another.
-->
<script lang="ts">
  import FolderPlus from "@lucide/svelte/icons/folder-plus";
  import RefreshCw from "@lucide/svelte/icons/refresh-cw";
  import FolderList from "#lib/components/FolderList.svelte";
  import type { Root } from "#lib/api.ts";
  import { plural } from "#lib/format.ts";
  import { Button, IconButton } from "#lib/ui/index.ts";

  interface Props {
    heading: string;
    /** The linked folders. Without any, only the heading shows. */
    roots: Root[];
    isScanning: boolean;
    onscan: () => void;
    onaddfolder: () => void;
    onremovefolder: (id: number) => void;
  }

  let { heading, roots, isScanning, onscan, onaddfolder, onremovefolder }: Props = $props();

  let showFolders = $state(false);
</script>

<header>
  <h1>{heading}</h1>
  {#if roots.length > 0}
    <Button variant="ghost" onclick={() => (showFolders = !showFolders)} aria-expanded={showFolders}>
      {plural(roots.length, "folder")}
    </Button>
    <IconButton
      icon={RefreshCw}
      label={isScanning ? "Scanning…" : "Rescan"}
      onclick={onscan}
      disabled={isScanning}
    />
    <Button variant="primary" icon={FolderPlus} onclick={onaddfolder} disabled={isScanning}>Add folder</Button>
  {/if}
</header>

{#if showFolders && roots.length > 0}
  <FolderList {roots} {isScanning} onremove={onremovefolder} />
{/if}

<style>
  /* Sticky, so books don't scroll underneath the window's corner buttons. */
  header {
    position: sticky;
    top: 0;
    z-index: 1;
    background: var(--bg-page);
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-1);
    min-height: var(--bar-height);
    padding-right: max(0px, var(--corner-width) - var(--space-4));
  }

  /* The inspector is then the one beside the window's corner buttons. */
  :global(.inspecting) header {
    padding-right: 0;
  }

  header > :global(.primary) {
    margin-left: var(--space-2);
  }

  h1 {
    flex: 1 1 160px;
    min-width: 0;
    margin: 0;
    font-family: var(--font-title);
    font-size: var(--fs-title);
    font-weight: 700;
    line-height: var(--lh-title);
    letter-spacing: -0.015em;
    overflow-wrap: anywhere;
  }
</style>
