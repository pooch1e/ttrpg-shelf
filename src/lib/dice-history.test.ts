/**
 * Tests for dice-history — its length, and what happens when the saved copy is
 * damaged or can't be reached.
 */
import { beforeEach, describe, expect, it, vi } from "vitest";
import { type Roll } from "./dice";
import { addToHistory, loadHistory, saveHistory } from "./dice-history";

const STORAGE_KEY = "shelf.diceHistory";

let storage: Map<string, string>;

const flatRoll = (total: number): Roll => ({
  expression: String(total),
  terms: [{ term: { kind: "constant", sign: 1, value: total }, dice: [], subtotal: total }],
  total,
});

beforeEach(() => {
  storage = new Map();
  vi.stubGlobal("localStorage", {
    getItem: (key: string) => storage.get(key) ?? null,
    setItem: (key: string, value: string) => void storage.set(key, value),
  });
});

describe("addToHistory", () => {
  it("puts the newest roll first and forgets the oldest after twenty", () => {
    let history: Roll[] = [];
    for (let total = 1; total <= 21; total++) history = addToHistory(history, flatRoll(total));
    expect(history).toHaveLength(20);
    expect([history[0].total, history[19].total]).toEqual([21, 2]);
  });
});

describe("loadHistory", () => {
  it("returns what was saved", () => {
    saveHistory([flatRoll(7), flatRoll(3)]);
    expect(loadHistory()).toEqual([flatRoll(7), flatRoll(3)]);
  });

  it("is empty before the first roll", () => {
    expect(loadHistory()).toEqual([]);
  });

  it("skips entries that would break the page, and keeps the rest", () => {
    const damaged = [
      null,
      { ...flatRoll(1), total: "1" },
      { ...flatRoll(1), expression: 1 },
      { ...flatRoll(1), terms: "d6" },
      { ...flatRoll(1), terms: [{ dice: [] }] },
      { ...flatRoll(1), terms: [{ term: { kind: "constant", sign: 1, value: 1 } }] },
      flatRoll(4),
    ];
    storage.set(STORAGE_KEY, JSON.stringify(damaged));
    expect(loadHistory()).toEqual([flatRoll(4)]);
  });

  it("is empty when the saved copy isn't a list", () => {
    storage.set(STORAGE_KEY, '{"total":4}');
    expect(loadHistory()).toEqual([]);
    storage.set(STORAGE_KEY, "[not json");
    expect(loadHistory()).toEqual([]);
  });

  it("shows no more than twenty, however many were saved", () => {
    storage.set(STORAGE_KEY, JSON.stringify(Array(25).fill(flatRoll(4))));
    expect(loadHistory()).toHaveLength(20);
  });
});

it("carries on when storage is unavailable", () => {
  vi.stubGlobal("localStorage", undefined);
  expect(loadHistory()).toEqual([]);
  expect(() => saveHistory([flatRoll(4)])).not.toThrow();
});
