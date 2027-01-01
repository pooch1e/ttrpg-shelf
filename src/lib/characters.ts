/**
 * characters — small helpers for showing and copying characters.
 */
import type { Character, CharacterDetails } from "./api";

/** Shown while a character has no name, since it's saved before one is typed. */
export const UNNAMED = "Unnamed character";

/** Everything needed to make a copy, which shares nothing with the original. */
export function copyOf({ name, player, stats, sections }: CharacterDetails): CharacterDetails {
  return structuredClone({ name: `${name || UNNAMED} (copy)`, player, stats, sections });
}

/** One line for the list: the player, then the first few stats. */
export function summary({ player, stats }: Character): string {
  const filled = stats.filter((s) => s.value).slice(0, 4);
  return [player, ...filled.map((s) => `${s.label} ${s.value}`.trim())].filter(Boolean).join(" · ");
}
