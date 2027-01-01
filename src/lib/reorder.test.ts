/**
 * Tests for reorder — swapping an item with its neighbour, and stopping at the
 * ends of the list.
 */
import { describe, expect, it } from "vitest";
import { canStep, moveByStep } from "./reorder";

const stats = ["STR", "DEX", "CON"];

describe("moveByStep", () => {
  it("moves an item up or down by one place", () => {
    expect(moveByStep(stats, 2, -1)).toEqual(["STR", "CON", "DEX"]);
    expect(moveByStep(stats, 0, 1)).toEqual(["DEX", "STR", "CON"]);
  });

  it("leaves the original list alone", () => {
    moveByStep(stats, 0, 1);
    expect(stats).toEqual(["STR", "DEX", "CON"]);
  });

  it("changes nothing at the ends of the list", () => {
    expect(moveByStep(stats, 0, -1)).toEqual(["STR", "DEX", "CON"]);
    expect(moveByStep(stats, 2, 1)).toEqual(["STR", "DEX", "CON"]);
  });
});

describe("canStep", () => {
  it("is false only past the ends of the list", () => {
    expect([canStep(stats, 0, -1), canStep(stats, 0, 1)]).toEqual([false, true]);
    expect([canStep(stats, 2, -1), canStep(stats, 2, 1)]).toEqual([true, false]);
    expect([canStep(stats, 1, -1), canStep(stats, 1, 1)]).toEqual([true, true]);
  });
});
