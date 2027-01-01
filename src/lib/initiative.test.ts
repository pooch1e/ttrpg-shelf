/**
 * Tests for initiative — turn order, ties, round counting, and changes made in
 * the middle of a fight. Combatants are named after letters, and an order is
 * written as one line, such as "B A C".
 */
import { describe, expect, it } from "vitest";
import type { Encounter } from "./api";
import {
  EMPTY_ENCOUNTER,
  addCombatant,
  canMoveCombatant,
  moveCombatant,
  removeCombatant,
  rollMissingScores,
  setScore,
  startNextTurn,
} from "./initiative";

const encounterOf = (...combatants: [name: string, score: number | null][]) =>
  combatants.reduce(
    (encounter, [name, score]) => addCombatant(encounter, { name, score, characterId: null }),
    EMPTY_ENCOUNTER,
  );

const orderOf = (encounter: Encounter) => encounter.combatants.map((combatant) => combatant.name).join(" ");

const idOf = (encounter: Encounter, name: string) =>
  encounter.combatants.find((combatant) => combatant.name === name)!.id;

/** The round and whose turn it is, such as "2:A". */
function turnOf({ round, turnId, combatants }: Encounter): string {
  return `${round}:${combatants.find((combatant) => combatant.id === turnId)?.name ?? "nobody"}`;
}

function afterTurns(encounter: Encounter, count: number): Encounter {
  return count === 0 ? encounter : afterTurns(startNextTurn(encounter), count - 1);
}

describe("order", () => {
  it("is highest first, with missing scores last", () => {
    const encounter = encounterOf(["A", null], ["B", -2], ["C", 15], ["D", null], ["E", 0]);
    expect(orderOf(encounter)).toBe("C E B A D");
  });

  it("follows a changed score", () => {
    const encounter = encounterOf(["A", 10], ["B", 5]);
    expect(orderOf(setScore(encounter, idOf(encounter, "B"), 12))).toBe("B A");
    expect(orderOf(setScore(encounter, idOf(encounter, "A"), null))).toBe("B A");
  });

  it("puts a newcomer after anyone on the same score", () => {
    expect(orderOf(encounterOf(["A", 10], ["B", 10], ["C", 12]))).toBe("C A B");
  });

  it("rolls only for those without a score", () => {
    const encounter = rollMissingScores(encounterOf(["A", 10], ["B", null], ["C", null]), () => 20);
    expect(encounter.combatants.map(({ name, score }) => `${name}=${score}`)).toEqual(["B=20", "C=20", "A=10"]);
  });

  it("never gives two combatants the same id", () => {
    const original = encounterOf(["A", 1], ["B", 2], ["C", 3]);
    const withoutA = removeCombatant(original, idOf(original, "A"));
    const withNewcomer = addCombatant(withoutA, { name: "D", score: 4, characterId: null });
    expect(new Set(withNewcomer.combatants.map((combatant) => combatant.id)).size).toBe(3);
  });
});

describe("ties", () => {
  const encounter = encounterOf(["A", 15], ["B", 10], ["C", 10], ["D", null], ["E", null]);
  const canMove = (name: string, step: -1 | 1) => canMoveCombatant(encounter, idOf(encounter, name), step);

  it("can be reordered by hand", () => {
    expect(canMove("B", 1)).toBe(true);
    expect(orderOf(moveCombatant(encounter, idOf(encounter, "C"), -1))).toBe("A C B D E");
    expect(orderOf(moveCombatant(encounter, idOf(encounter, "D"), 1))).toBe("A B C E D");
  });

  it("are the only thing that can be", () => {
    expect([canMove("A", -1), canMove("B", -1), canMove("C", 1), canMove("E", 1)]).toEqual([false, false, false, false]);
    expect(moveCombatant(encounter, idOf(encounter, "B"), -1)).toBe(encounter);
    expect(canMoveCombatant(encounter, 99, 1)).toBe(false);
  });

  it("keep the chosen order when someone else's score changes", () => {
    const reordered = moveCombatant(encounter, idOf(encounter, "C"), -1);
    expect(orderOf(setScore(reordered, idOf(encounter, "A"), 3))).toBe("C B A D E");
  });
});

describe("turns", () => {
  const encounter = encounterOf(["A", 15], ["B", 10], ["C", 5]);

  it("start at the top of round 1 and count rounds", () => {
    expect(turnOf(encounter)).toBe("0:nobody");
    const turns = [1, 2, 3, 4, 7].map((count) => turnOf(afterTurns(encounter, count)));
    expect(turns).toEqual(["1:A", "1:B", "1:C", "2:A", "3:A"]);
  });

  it("do nothing with nobody in the encounter", () => {
    expect(startNextTurn(EMPTY_ENCOUNTER)).toEqual(EMPTY_ENCOUNTER);
  });

  it("count every turn of a lone combatant as a round", () => {
    expect(turnOf(afterTurns(encounterOf(["A", 1]), 3))).toBe("3:A");
  });

  it("stay with the same combatant when the order changes", () => {
    const onTurnOfB = afterTurns(encounter, 2);
    expect(turnOf(setScore(onTurnOfB, idOf(encounter, "B"), 1))).toBe("1:B");
    expect(turnOf(addCombatant(onTurnOfB, { name: "D", score: 20, characterId: null }))).toBe("1:B");
  });

  it("pass on when the combatant whose turn it is leaves", () => {
    expect(turnOf(removeCombatant(afterTurns(encounter, 2), idOf(encounter, "B")))).toBe("1:C");
    expect(turnOf(removeCombatant(afterTurns(encounter, 3), idOf(encounter, "C")))).toBe("2:A");
    expect(turnOf(removeCombatant(afterTurns(encounter, 2), idOf(encounter, "A")))).toBe("1:B");
  });

  it("end when everyone has left", () => {
    const started = afterTurns(encounterOf(["A", 1]), 2);
    expect(removeCombatant(started, idOf(started, "A"))).toEqual(EMPTY_ENCOUNTER);
  });
});
