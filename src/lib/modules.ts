/**
 * modules — the add-ons that get a button in the window's top right corner and
 * open in the sheet below it. To add one, write its content as a component
 * and list it here.
 */
import Dices from "@lucide/svelte/icons/dices";
import type { Component } from "svelte";
import DiceRoller from "#lib/components/DiceRoller.svelte";
import type { Icon } from "#lib/ui/icon.ts";

export interface Module {
  id: string;
  title: string;
  icon: Icon;
  /** Pressed with ⌘. Pick a key neither macOS nor the reader uses. */
  shortcut: string;
  /** Mounted each time the sheet opens, so it should focus its main control then. */
  content: Component;
}

export const MODULES: Module[] = [
  { id: "dice", title: "Dice roller", icon: Dices, shortcut: "d", content: DiceRoller },
];
