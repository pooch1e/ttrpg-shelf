<!--
  AddOnManager — the Add-ons screen: every module that ships with the app, with
  a switch to turn it on or off and, for modules that have them, its settings.
-->
<script lang="ts">
  import { onMount } from "svelte";
  import { isModuleOn, setModuleOn } from "#lib/module-choices.svelte.ts";
  import { moduleSheet } from "#lib/module-sheet.svelte.ts";
  import { MODULES, type Module } from "#lib/modules.ts";
  import { Switch } from "#lib/ui/index.ts";

  let { modules = MODULES }: { modules?: Module[] } = $props();

  const componentId = $props.id();
  let moduleList: HTMLElement;

  onMount(() => {
    // Settings can still be loading, so their heading is the first thing sure to be there.
    const openSettings = moduleList.querySelector<HTMLElement>("details[open] summary");
    (openSettings ?? moduleList.querySelector("input"))?.focus();
  });
</script>

<p class="intro">Turning an add-on off hides its button and keeps its data.</p>

<ul bind:this={moduleList}>
  {#each modules as module (module.id)}
    {@const { id, title, description, icon: ModuleIcon, shortcut, settings: Settings } = module}
    <li>
      <label>
        <span class="icon"><ModuleIcon size={16} aria-hidden="true" /></span>
        <span class="name">{title} <kbd>⌘{shortcut.toUpperCase()}</kbd></span>
        <Switch
          label={title}
          aria-describedby={`${componentId}-${id}`}
          checked={isModuleOn(module)}
          onchange={(event) => setModuleOn(id, event.currentTarget.checked)}
        />
        <span class="description" id={`${componentId}-${id}`}>{description}</span>
      </label>
      {#if Settings}
        <details open={moduleSheet.settingsId === id}>
          <summary aria-label={`${title} settings`}>Settings</summary>
          <div class="settings"><Settings /></div>
        </details>
      {/if}
    </li>
  {/each}
</ul>

<style>
  .intro {
    margin: 0 0 var(--space-2);
    color: var(--text-2);
  }

  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li {
    padding: var(--space-3) 0;
    border-top: 1px solid var(--line);
  }

  label {
    display: grid;
    grid-template-columns: 16px minmax(0, 1fr) auto;
    align-items: center;
    gap: var(--space-1) var(--space-2);
    cursor: pointer;
  }

  .icon {
    display: grid;
    color: var(--text-2);
  }

  .name {
    font-weight: 500;
    overflow-wrap: anywhere;
  }

  kbd {
    margin-left: var(--space-1);
    color: var(--text-3);
    font: inherit;
    font-size: var(--fs-smaller);
    font-weight: 400;
  }

  .description {
    grid-column: 2;
    color: var(--text-2);
    font-size: var(--fs-smaller);
  }

  details {
    margin: var(--space-2) 0 0 var(--space-5);
  }

  summary {
    width: fit-content;
    border-radius: var(--radius-s);
    color: var(--text-2);
    font-size: var(--fs-smaller);
    cursor: pointer;
  }

  summary:hover {
    color: var(--text);
  }

  .settings {
    padding-top: var(--space-2);
  }
</style>
