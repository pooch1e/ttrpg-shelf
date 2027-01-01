<!--
  ModuleFrame — the window around every view: the view itself, the buttons
  fixed in the top right corner, and the sheet that docks below them. The view
  shrinks to make room, so the sheet never covers it. Modules that are on get a
  button; the Add-ons and theme buttons come last and are always there, so they
  stay put as modules come and go.

  Views read two variables to stay clear of the buttons: --corner-width, for a
  bar that ends in the corner, and --corner-height, for a pane that sits under
  it. Both are zero while the sheet is open, since the buttons are over it then.
-->
<script lang="ts">
  import Monitor from "@lucide/svelte/icons/monitor";
  import Moon from "@lucide/svelte/icons/moon";
  import Puzzle from "@lucide/svelte/icons/puzzle";
  import Sun from "@lucide/svelte/icons/sun";
  import type { Snippet } from "svelte";
  import AddOnManager from "#lib/components/AddOnManager.svelte";
  import { isModuleOn } from "#lib/module-choices.svelte.ts";
  import { moduleSheet, toggleModule } from "#lib/module-sheet.svelte.ts";
  import { MODULES } from "#lib/modules.ts";
  import { cycleTheme, theme } from "#lib/theme.svelte.ts";
  import { IconButton } from "#lib/ui/index.ts";
  import { slideIn } from "#lib/ui/motion.ts";

  let { children }: { children: Snippet } = $props();

  const THEMES = {
    system: { icon: Monitor, label: "Theme: follow the system" },
    light: { icon: Sun, label: "Theme: light" },
    dark: { icon: Moon, label: "Theme: dark" },
  };

  /** Opens in the sheet like a module, but isn't listed as one, so it can't be turned off. */
  const ADD_ONS = { id: "add-ons", title: "Add-ons", content: AddOnManager };

  let corner: HTMLElement;
  let modules = $derived(MODULES.filter(isModuleOn));
  let open = $derived([ADD_ONS, ...modules].find((m) => m.id === moduleSheet.openId));

  function onWindowKeydown(event: KeyboardEvent) {
    // ⌘ only: on macOS, Ctrl with a letter edits text, such as Ctrl+D for "delete forward".
    if (!event.metaKey || event.ctrlKey || event.altKey || event.shiftKey) return;
    const target = modules.find((m) => m.shortcut === event.key.toLowerCase());
    if (!target) return;
    event.preventDefault();
    toggleModule(target.id);
  }

  function onSheetKeydown(event: KeyboardEvent) {
    if (event.key !== "Escape" || !open) return;
    event.stopPropagation();
    corner.querySelector<HTMLElement>("[aria-pressed='true']")?.focus();
    toggleModule(open.id);
  }
</script>

<svelte:window onkeydown={onWindowKeydown} />

<div class="frame" class:sheet-open={open} style:--corner-buttons={modules.length + 2}>
  <div class="view">{@render children()}</div>

  <div class="corner" role="toolbar" aria-label="Add-ons and theme" bind:this={corner}>
    {#each modules as { id, title, icon, shortcut } (id)}
      <IconButton
        {icon}
        label={title}
        title={`${title} (⌘${shortcut.toUpperCase()})`}
        aria-pressed={open?.id === id}
        onclick={() => toggleModule(id, { animate: true })}
      />
    {/each}
    <IconButton
      icon={Puzzle}
      label={ADD_ONS.title}
      aria-pressed={open?.id === ADD_ONS.id}
      onclick={() => toggleModule(ADD_ONS.id, { animate: true })}
    />
    <IconButton {...THEMES[theme.choice]} onclick={cycleTheme} />
  </div>

  {#if open}
    {@const Content = open.content}
    <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
    <aside class="sheet" aria-label={open.title} onkeydown={onSheetKeydown}>
      {#key open.id}
        <div class="slide" in:slideIn={{ animate: moduleSheet.animate }}>
          <h2>{open.title}</h2>
          <div class="content"><Content /></div>
        </div>
      {/key}
    </aside>
  {/if}
</div>

<style>
  .frame {
    --corner-width: calc(
      var(--corner-buttons) * (var(--icon-button-width) + var(--space-1)) + var(--space-3)
    );
    --corner-height: var(--bar-height);
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    height: 100vh;
  }

  .sheet-open {
    --corner-width: 0px;
    --corner-height: 0px;
    grid-template-columns: minmax(0, 1fr) var(--sheet-width);
  }

  .view {
    min-width: 0;
    min-height: 0;
  }

  .corner {
    position: fixed;
    top: 0;
    right: var(--space-3);
    z-index: var(--layer-corner);
    display: flex;
    align-items: center;
    gap: var(--space-1);
    height: var(--bar-height);
  }

  .sheet {
    min-height: 0;
    overflow: hidden;
    border-left: 1px solid var(--line);
    background: var(--bg-side);
  }

  .slide {
    display: flex;
    flex-direction: column;
    height: 100%;
  }

  h2 {
    flex: none;
    margin: 0;
    padding: 0 var(--space-4);
    font-family: var(--font-title);
    font-size: var(--fs-medium);
    font-weight: 600;
    line-height: var(--bar-height);
  }

  .content {
    flex: 1;
    min-height: 0;
    padding: var(--space-1) var(--space-4) var(--space-4);
    overflow-y: auto;
  }
</style>
