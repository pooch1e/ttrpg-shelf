/**
 * Tests for initiative — turn order, ties, round counting, and changes made in
 * the middle of a fight.
 */
import { describe, expect, it } from "vitest";
import type { Encounter } from "./api";
import { EMPTY, add, canMove, move, nextTurn, remove, rollMissing, setScore } from "./initiative";

const join = (...people: [name: string, score: number | null][]) =>
  people.reduce((e, [name, score]) => add(e, { name, score, characterId: null }), EMPTY);
const names = (e: Encounter) => e.combatants.map((c) => c.name).join(" ");
const id = (e: Encounter, name: string) => e.combatants.find((c) => c.name === name)!.id;
const turn = (e: Encounter) => `${e.round}:${e.combatants.find((c) => c.id === e.turnId)?.name ?? "-"}`;
const advance = (e: Encounter, times: number) => Array.from({ length: times }).reduce<Encounter>(nextTurn, e);

describe("order", () => {
  it("is highest first, with missing scores last", () => {
    expect(names(join(["a", null], ["b", -2], ["c", 15], ["d", null], ["e", 0]))).toBe("c e b a d");
  });

  it("follows a changed score", () => {
    const e = join(["a", 10], ["b", 5]);
    expect(names(setScore(e, id(e, "b"), 12))).toBe("b a");
    expect(names(setScore(e, id(e, "a"), null))).toBe("b a");
  });

  it("puts a newcomer after anyone on the same score", () => {
    expect(names(join(["a", 10], ["b", 10], ["c", 12]))).toBe("c a b");
  });

  it("rolls only for those without a score", () => {
    const e = rollMissing(join(["a", 10], ["b", null], ["c", null]), () => 20);
    expect(e.combatants.map((c) => [c.name, c.score])).toEqual([["b", 20], ["c", 20], ["a", 10]]);
  });

  it("never gives two combatants the same id", () => {
    let e = join(["a", 1], ["b", 2], ["c", 3]);
    e = add(remove(e, id(e, "a")), { name: "d", score: 4, characterId: null });
    expect(new Set(e.combatants.map((c) => c.id)).size).toBe(3);
  });
});

describe("ties", () => {
  const e = join(["a", 15], ["b", 10], ["c", 10], ["d", null], ["f", null]);

  it("can be reordered by hand, and only ties", () => {
    expect(names(move(e, id(e, "c"), -1))).toBe("a c b d f");
    expect(names(move(e, id(e, "d"), 1))).toBe("a b c f d");
    expect(move(e, id(e, "b"), -1)).toBe(e);
    expect(canMove(e, id(e, "b"), 1)).toBe(true);
    expect(canMove(e, id(e, "c"), 1)).toBe(false);
    expect(canMove(e, id(e, "a"), -1)).toBe(false);
    expect(canMove(e, id(e, "f"), 1)).toBe(false);
    expect(canMove(e, 99, 1)).toBe(false);
  });

  it("keep the chosen order when someone else's score changes", () => {
    const chosen = move(e, id(e, "c"), -1);
    expect(names(setScore(chosen, id(e, "a"), 3))).toBe("c b a d f");
  });
});

describe("turns", () => {
  const e = join(["a", 15], ["b", 10], ["c", 5]);

  it("start at the top of round 1 and count rounds", () => {
    expect(turn(e)).toBe("0:-");
    expect([1, 2, 3, 4, 7].map((n) => turn(advance(e, n)))).toEqual(["1:a", "1:b", "1:c", "2:a", "3:a"]);
  });

  it("do nothing with nobody in the encounter", () => {
    expect(nextTurn(EMPTY)).toEqual(EMPTY);
  });

  it("count every turn of a lone combatant as a round", () => {
    expect(turn(advance(join(["a", 1]), 3))).toBe("3:a");
  });

  it("stay with the same combatant when the order changes", () => {
    const fighting = advance(e, 2);
    expect(turn(setScore(fighting, id(e, "b"), 1))).toBe("1:b");
    expect(turn(add(fighting, { name: "d", score: 20, characterId: null }))).toBe("1:b");
  });

  it("pass on when the combatant whose turn it is leaves", () => {
    expect(turn(remove(advance(e, 2), id(e, "b")))).toBe("1:c");
    expect(turn(remove(advance(e, 3), id(e, "c")))).toBe("2:a");
    expect(turn(remove(advance(e, 2), id(e, "a")))).toBe("1:b");
  });

  it("end when everyone has left", () => {
    const e = advance(join(["a", 1]), 2);
    expect(remove(e, id(e, "a"))).toEqual(EMPTY);
  });
});
