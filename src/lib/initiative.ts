/**
 * initiative — the rules for running an encounter: who goes in what order,
 * whose turn it is, and which round it is. Combatants always stay sorted by
 * score, highest first, so only ties can be reordered by hand. Every function
 * returns a new encounter and leaves the old one alone.
 */
import type { Combatant, Encounter } from "./api";

export const EMPTY: Encounter = { round: 0, turnId: null, combatants: [] };

/** Anyone without a score yet goes last. */
const rank = (c: Combatant) => c.score ?? -Infinity;

/** Array sorting keeps ties in their current order, so hand-made choices last. */
function sorted(combatants: Combatant[]): Combatant[] {
  // Two missing scores would subtract to NaN, so compare rather than subtract.
  return combatants.toSorted((a, b) => (rank(a) === rank(b) ? 0 : rank(a) < rank(b) ? 1 : -1));
}

/** Adds a combatant, after anyone already on the same score. */
export function add(encounter: Encounter, combatant: Omit<Combatant, "id">): Encounter {
  const id = Math.max(0, ...encounter.combatants.map((c) => c.id)) + 1;
  return { ...encounter, combatants: sorted([...encounter.combatants, { id, ...combatant }]) };
}

/** Removes a combatant. If it was their turn, it passes to whoever is next. */
export function remove(encounter: Encounter, id: number): Encounter {
  const combatants = encounter.combatants.filter((c) => c.id !== id);
  if (combatants.length === 0) return EMPTY;
  if (encounter.turnId !== id) return { ...encounter, combatants };
  const { round, turnId } = nextTurn(encounter);
  return { round, turnId, combatants };
}

export function setScore(encounter: Encounter, id: number, score: number | null): Encounter {
  return {
    ...encounter,
    combatants: sorted(encounter.combatants.map((c) => (c.id === id ? { ...c, score } : c))),
  };
}

/** Gives a score to everyone who doesn't have one. */
export function rollMissing(encounter: Encounter, roll: () => number): Encounter {
  return {
    ...encounter,
    combatants: sorted(encounter.combatants.map((c) => (c.score === null ? { ...c, score: roll() } : c))),
  };
}

/** Whether the combatant is tied with the one above (-1) or below (1). */
export function canMove({ combatants }: Encounter, id: number, step: -1 | 1): boolean {
  const index = combatants.findIndex((c) => c.id === id);
  const neighbour = combatants[index + step];
  return index >= 0 && neighbour !== undefined && rank(neighbour) === rank(combatants[index]);
}

/** Swaps the combatant with the one above or below, if they're tied. */
export function move(encounter: Encounter, id: number, step: -1 | 1): Encounter {
  if (!canMove(encounter, id, step)) return encounter;
  const combatants = [...encounter.combatants];
  const index = combatants.findIndex((c) => c.id === id);
  [combatants[index], combatants[index + step]] = [combatants[index + step], combatants[index]];
  return { ...encounter, combatants };
}

/** Starts the encounter, or passes the turn on. After the last turn, a new round begins. */
export function nextTurn(encounter: Encounter): Encounter {
  const { combatants, turnId, round } = encounter;
  if (combatants.length === 0) return encounter;
  const index = combatants.findIndex((c) => c.id === turnId);
  const next = (index + 1) % combatants.length;
  // Before the start nobody has the turn, so index is -1 and this is round 1.
  return { combatants, turnId: combatants[next].id, round: next === 0 ? round + 1 : round };
}
