/**
 * initiative — the rules for running an encounter: who goes in what order,
 * whose turn it is, and which round it is. Combatants always stay sorted by
 * score, highest first, so only ties can be reordered by hand. Every function
 * returns a new encounter and leaves the old one alone.
 */
import type { Combatant, Encounter } from "./api";
import { moveByStep, type Step } from "./reorder";

export const EMPTY_ENCOUNTER: Encounter = { round: 0, turnId: null, combatants: [] };

/** Anyone without a score yet goes last. */
const scoreToSortBy = (combatant: Combatant) => combatant.score ?? -Infinity;

/**
 * Sorting keeps ties in their current order, so hand-made choices last. Two
 * missing scores subtract to NaN, which sorting also treats as a tie.
 */
const sortByScore = (combatants: Combatant[]): Combatant[] =>
  combatants.toSorted((first, second) => scoreToSortBy(second) - scoreToSortBy(first));

/** Adds a combatant, after anyone already on the same score. */
export function addCombatant(encounter: Encounter, newcomer: Omit<Combatant, "id">): Encounter {
  const highestId = Math.max(0, ...encounter.combatants.map((combatant) => combatant.id));
  return { ...encounter, combatants: sortByScore([...encounter.combatants, { id: highestId + 1, ...newcomer }]) };
}

/** Removes a combatant. If it was their turn, it passes to whoever is next. */
export function removeCombatant(encounter: Encounter, id: number): Encounter {
  const combatants = encounter.combatants.filter((combatant) => combatant.id !== id);
  if (combatants.length === 0) return EMPTY_ENCOUNTER;
  if (encounter.turnId !== id) return { ...encounter, combatants };
  const { round, turnId } = startNextTurn(encounter);
  return { round, turnId, combatants };
}

export function setScore(encounter: Encounter, id: number, score: number | null): Encounter {
  const combatants = encounter.combatants.map((combatant) =>
    combatant.id === id ? { ...combatant, score } : combatant,
  );
  return { ...encounter, combatants: sortByScore(combatants) };
}

/** Gives a score to everyone who doesn't have one. */
export function rollMissingScores(encounter: Encounter, rollScore: () => number): Encounter {
  const combatants = encounter.combatants.map((combatant) =>
    combatant.score === null ? { ...combatant, score: rollScore() } : combatant,
  );
  return { ...encounter, combatants: sortByScore(combatants) };
}

/** Whether the combatant is tied with the one above or below. */
export function canMoveCombatant({ combatants }: Encounter, id: number, step: Step): boolean {
  const index = combatants.findIndex((combatant) => combatant.id === id);
  const neighbour = combatants[index + step];
  return index >= 0 && neighbour !== undefined && scoreToSortBy(neighbour) === scoreToSortBy(combatants[index]);
}

/** Swaps the combatant with the one above or below, if they're tied. */
export function moveCombatant(encounter: Encounter, id: number, step: Step): Encounter {
  if (!canMoveCombatant(encounter, id, step)) return encounter;
  const index = encounter.combatants.findIndex((combatant) => combatant.id === id);
  return { ...encounter, combatants: moveByStep(encounter.combatants, index, step) };
}

/** Starts the encounter, or passes the turn on. After the last turn, a new round begins. */
export function startNextTurn(encounter: Encounter): Encounter {
  const { combatants, turnId, round } = encounter;
  if (combatants.length === 0) return encounter;
  // Before the start nobody has the turn, so this is -1 and the first combatant is next.
  const currentIndex = combatants.findIndex((combatant) => combatant.id === turnId);
  const nextIndex = (currentIndex + 1) % combatants.length;
  const isNewRound = nextIndex === 0;
  return { combatants, turnId: combatants[nextIndex].id, round: isNewRound ? round + 1 : round };
}
