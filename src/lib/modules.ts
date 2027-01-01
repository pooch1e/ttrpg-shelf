/**
 * modules — the add-ons that get a button in the window's top right corner and
 * open in the sheet below it. To add one, write its content as a component
 * and list it here. The Add-ons screen turns each one on and off.
 */
import Dices from "@lucide/svelte/icons/dices";
import MessageSquareText from "@lucide/svelte/icons/message-square-text";
import NotebookPen from "@lucide/svelte/icons/notebook-pen";
import Users from "@lucide/svelte/icons/users";
import type { Component } from "svelte";
import Assistant from "#lib/components/Assistant.svelte";
import AssistantSettings from "#lib/components/AssistantSettings.svelte";
import Characters from "#lib/components/Characters.svelte";
import DiceRoller from "#lib/components/DiceRoller.svelte";
import Notes from "#lib/components/Notes.svelte";
import type { Icon } from "#lib/ui/icon.ts";

export interface Module {
  /** Saved with the on or off choice, so don't change it. "add-ons" is taken. */
  id: string;
  title: string;
  /** One line for the Add-ons screen. */
  description: string;
  icon: Icon;
  /** Pressed with ⌘. Pick a key neither macOS nor the reader uses. */
  shortcut: string;
  /** Mounted each time the sheet opens, so it should focus its main control then. */
  content: Component;
  /** Off until someone turns it on, for a module that needs setting up first. */
  startsOff?: boolean;
  /** Shown on the Add-ons screen, even while the module is off. */
  settings?: Component;
}

export const MODULES: Module[] = [
  {
    id: "dice",
    title: "Dice roller",
    description: "Roll dice with quick buttons or notation like 2d6+3.",
    icon: Dices,
    shortcut: "d",
    content: DiceRoller,
  },
  {
    id: "notes",
    title: "Notes",
    description: "Write notes for a campaign or one of its sessions.",
    icon: NotebookPen,
    shortcut: "j",
    content: Notes,
  },
  {
    id: "characters",
    title: "Characters",
    description: "Keep a campaign's player characters and run initiative.",
    icon: Users,
    shortcut: "k",
    content: Characters,
  },
  {
    id: "assistant",
    title: "Assistant",
    description: "Ask about your campaign, describe a scene or write a recap. Needs a Claude or DeepSeek key.",
    icon: MessageSquareText,
    shortcut: "i",
    content: Assistant,
    startsOff: true,
    settings: AssistantSettings,
  },
];
