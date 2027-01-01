/**
 * module-choices — which modules are turned on, remembered between launches.
 * Only modules someone has switched are saved, so a module added in a later
 * version follows its own default.
 */
import { moduleSheet } from "#lib/module-sheet.svelte.ts";
import type { Module } from "#lib/modules.ts";

const STORAGE_KEY = "shelf.modules";

/** On or off by module id, for modules someone has switched. */
export const moduleChoices = $state<Record<string, boolean>>(load());

function load(): Record<string, boolean> {
  try {
    return parseChoices(localStorage.getItem(STORAGE_KEY));
  } catch {
    return {};
  }
}

/** Saved choices are untrusted: anything that isn't a plain on or off is dropped. */
export function parseChoices(saved: string | null): Record<string, boolean> {
  try {
    const choices: unknown = JSON.parse(saved ?? "{}");
    if (typeof choices !== "object" || choices === null || Array.isArray(choices)) return {};
    return Object.fromEntries(Object.entries(choices).filter(([, isOn]) => typeof isOn === "boolean"));
  } catch {
    return {};
  }
}

export function isModuleOn({ id, startsOff = false }: Pick<Module, "id" | "startsOff">): boolean {
  return moduleChoices[id] ?? !startsOff;
}

/** Turning a module off also closes it, but never touches what it has saved. */
export function setModuleOn(id: string, isOn: boolean) {
  moduleChoices[id] = isOn;
  if (!isOn && moduleSheet.openId === id) moduleSheet.openId = null;
  try {
    localStorage.setItem(STORAGE_KEY, JSON.stringify(moduleChoices));
  } catch {
    // The choice still holds until the app closes.
  }
}
