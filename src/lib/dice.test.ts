/**
 * dice.test — covers dice notation parsing, its limits and errors, keep
 * highest/lowest, totals, and the fairness bounds of the crypto roller.
 */
import { describe, expect, it } from "vitest";
import { LIMITS, cryptoRng, parse, roll, type Rng, type Roll } from "./dice";

/** Returns the given faces in order, then repeats the last one. */
function fixed(...faces: number[]): Rng {
  let i = 0;
  return () => faces[Math.min(i++, faces.length - 1)];
}

function rolled(input: string, rng: Rng): Roll {
  const result = roll(input, rng);
  if (!result.ok) throw new Error(result.error);
  return result.value;
}

function errorFor(input: string): string {
  const result = parse(input);
  if (result.ok) throw new Error(`expected ${input} to be rejected`);
  return result.error;
}

describe("parse", () => {
  it("reads NdM", () => {
    expect(parse("2d6")).toEqual({
      ok: true,
      value: [{ kind: "dice", sign: 1, count: 2, sides: 6 }],
    });
  });

  it("treats a bare die as one die", () => {
    expect(parse("d20")).toMatchObject({ ok: true, value: [{ count: 1, sides: 20 }] });
  });

  it("reads d% as a d100", () => {
    expect(parse("d%")).toMatchObject({ ok: true, value: [{ count: 1, sides: 100 }] });
  });

  it("reads keep highest and lowest, defaulting to one die", () => {
    expect(parse("4d6kh3")).toMatchObject({ ok: true, value: [{ keep: { mode: "high", count: 3 } }] });
    expect(parse("2d20kl")).toMatchObject({ ok: true, value: [{ keep: { mode: "low", count: 1 } }] });
  });

  it("reads several signed terms and constants", () => {
    expect(parse("2d6 + 1d4 - 1")).toEqual({
      ok: true,
      value: [
        { kind: "dice", sign: 1, count: 2, sides: 6 },
        { kind: "dice", sign: 1, count: 1, sides: 4 },
        { kind: "constant", sign: -1, value: 1 },
      ],
    });
  });

  it("ignores case and whitespace", () => {
    expect(parse(" 2D6 KH1 ")).toMatchObject({ ok: true, value: [{ count: 2, sides: 6 }] });
  });

  it("allows a leading minus", () => {
    expect(parse("-d4")).toMatchObject({ ok: true, value: [{ sign: -1, sides: 4 }] });
  });

  it.each([
    ["", "Type some dice"],
    ["   ", "Type some dice"],
    ["2d", "Couldn't read"],
    ["2d6 3", "Join terms"],
    ["1 2", "Join terms"],
    ["2x6", "Couldn't read"],
    ["0d6", "at least one die"],
    ["2d0", "at least one side"],
    ["2d6kh3", "between 1 and 2"],
    ["2d6kh0", "between 1 and 2"],
  ])("rejects %j", (input, message) => {
    expect(errorFor(input)).toContain(message);
  });

  it("enforces its limits", () => {
    expect(errorFor(`${LIMITS.dicePerTerm + 1}d6`)).toContain("at most");
    expect(errorFor(`d${LIMITS.sides + 1}`)).toContain("at most");
    expect(errorFor(`${LIMITS.constant + 1}`)).toContain("at most");
    expect(errorFor(Array(LIMITS.terms + 1).fill("1").join("+"))).toContain("terms");
    expect(errorFor("1".repeat(LIMITS.inputLength + 1))).toContain("characters");
    expect(errorFor("1000000d1000000")).toContain("at most");
  });
});

describe("roll", () => {
  it("adds dice and constants", () => {
    const result = rolled("2d6+3", fixed(4, 5));
    expect(result.total).toBe(12);
    expect(result.terms[0].dice).toEqual([
      { value: 4, kept: true },
      { value: 5, kept: true },
    ]);
  });

  it("subtracts negative terms and can go below zero", () => {
    expect(rolled("1d4-5", fixed(2)).total).toBe(-3);
    expect(rolled("-1d6", fixed(6)).total).toBe(-6);
  });

  it("keeps the highest dice", () => {
    const result = rolled("4d6kh3", fixed(3, 6, 1, 5));
    expect(result.total).toBe(14);
    expect(result.terms[0].dice.map((d) => d.kept)).toEqual([true, true, false, true]);
  });

  it("keeps the lowest die for disadvantage", () => {
    const result = rolled("2d20kl1", fixed(17, 4));
    expect(result.total).toBe(4);
    expect(result.terms[0].dice.map((d) => d.kept)).toEqual([false, true]);
  });

  it("breaks ties by keeping the earlier die", () => {
    const result = rolled("3d6kh1", fixed(5, 5, 2));
    expect(result.terms[0].dice.map((d) => d.kept)).toEqual([true, false, false]);
  });

  it("returns a canonical expression that parses back", () => {
    const result = rolled(" 4D6KH3 -1 + d% ", fixed(1));
    expect(result.expression).toBe("4d6kh3 - 1 + 1d100");
    expect(parse(result.expression).ok).toBe(true);
  });

  it("passes parse errors through", () => {
    expect(roll("nope")).toMatchObject({ ok: false });
  });
});

describe("cryptoRng", () => {
  it.each([1, 2, 6, 20, 100, LIMITS.sides])("stays within 1..%i", (sides) => {
    const seen = new Set<number>();
    for (let i = 0; i < 2000; i++) {
      const value = cryptoRng(sides);
      expect(Number.isInteger(value)).toBe(true);
      expect(value).toBeGreaterThanOrEqual(1);
      expect(value).toBeLessThanOrEqual(sides);
      seen.add(value);
    }
    if (sides <= 20) expect(seen.size).toBe(sides);
  });
});
