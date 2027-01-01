/**
 * characters — small helpers for showing and copying characters.
 */
import type { Character, CharacterDetails } from "./api";

/** Shown while a character has no name, since it's saved before one is typed. */
export const UNNAMED_CHARACTER = "Unnamed character";

/** How many stats fit on a character's line in the list. */
const STATS_IN_SUMMARY = 4;

/** Everything needed to make a copy, which shares nothing with the original. */
export function copyCharacter({ name, player, stats, sections }: CharacterDetails): CharacterDetails {
  return structuredClone({ name: `${name || UNNAMED_CHARACTER} (copy)`, player, stats, sections });
}

/** One line for the list: the player, then the first few stats. */
export function summariseCharacter({ player, stats }: Character): string {
  const statsToShow = stats.filter((stat) => stat.value).slice(0, STATS_IN_SUMMARY);
  return [player, ...statsToShow.map(({ label, value }) => `${label} ${value}`.trim())].filter(Boolean).join(" · ");
}
