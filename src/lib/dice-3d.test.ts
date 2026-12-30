/**
 * dice-3d.test — checks that every die is a proper solid, that each number can
 * be landed on and read, and which dice the tray shows for a roll.
 */
import { describe, expect, it } from "vitest";
import { roll, type Roll } from "./dice";
import {
  MAX_TRAY_DICE,
  SHAPES,
  cross,
  dot,
  land,
  motionAt,
  randomThrow,
  trayDice,
  visibleFaces,
} from "./dice-3d";

const CORNERS: Record<number, number> = { 4: 3, 6: 4, 8: 3, 10: 4, 12: 5, 20: 3 };
const ALL = Object.entries(SHAPES).map(([sides, shape]) => ({ sides: Number(sides), shape }));

function rolled(input: string, ...faces: number[]): Roll {
  let i = 0;
  const result = roll(input, () => faces[Math.min(i++, faces.length - 1)]);
  if (!result.ok) throw new Error(result.error);
  return result.value;
}

const labels = (r: Roll) => trayDice(r).shown.map((die) => die.label(die.landed.value));

describe.each(ALL)("d$sides", ({ sides, shape }) => {
  it("has flat, outward faces numbered once each", () => {
    expect(shape.faces.map((f) => f.value).sort((a, b) => a - b)).toEqual(
      Array.from({ length: sides }, (_, i) => i + 1),
    );
    for (const face of shape.faces) {
      expect(face.vertices).toHaveLength(CORNERS[sides]);
      for (const v of face.vertices) {
        expect(dot(v, face.normal)).toBeCloseTo(dot(face.centre, face.normal));
      }
      expect(dot(face.centre, face.normal)).toBeGreaterThan(0);
      const [a, b, c] = face.vertices;
      const edge = (p: typeof a, q: typeof a) => [q[0] - p[0], q[1] - p[1], q[2] - p[2]] as const;
      expect(dot(cross(edge(a, b), edge(b, c)), face.normal)).toBeGreaterThan(0);
    }
  });

  it("points the landed face at the viewer, upright, for every number", () => {
    shape.faces.forEach((face, i) => {
      const faces = land(shape, face);
      const others = faces.filter((_, j) => j !== i).map((f) => f.normal[2]);
      expect(faces[i].normal[2]).toBeGreaterThan(Math.max(...others) + 0.05);
      expect(faces[i].up[1]).toBeGreaterThan(0.8);
      expect(others.some((z) => z > 0.05)).toBe(true);
    });
  });
});

describe("trayDice", () => {
  it("lands each die on its rolled number", () => {
    expect(labels(rolled("1d20+2d6+1d4", 17, 3, 6, 2))).toEqual(["17", "3", "6", "2"]);
  });

  it.each([
    [100, ["00", "0"]],
    [7, ["00", "7"]],
    [40, ["40", "0"]],
    [99, ["90", "9"]],
  ])("shows a d100 roll of %i as tens and units", (value, expected) => {
    expect(labels(rolled("d100", value))).toEqual(expected);
  });

  it("marks dropped dice", () => {
    expect(trayDice(rolled("2d20kh1", 4, 18)).shown.map((d) => d.kept)).toEqual([false, true]);
  });

  it("counts dice it has no room or no solid for", () => {
    const many = trayDice(rolled("8d6", 1));
    expect(many.shown).toHaveLength(MAX_TRAY_DICE);
    expect(many.hidden).toBe(8 - MAX_TRAY_DICE);
    expect(trayDice(rolled("1d20+1d3", 2))).toMatchObject({ shown: [{ kept: true }], hidden: 1 });
    expect(trayDice(rolled("3d100", 55))).toMatchObject({ hidden: 1 });
  });

  it("leaves out saved dice with impossible values", () => {
    const damaged = rolled("d6", 99);
    expect(trayDice(damaged)).toEqual({ shown: [], hidden: 1 });
  });
});

describe("motion", () => {
  it("ends at rest in the landing pose", () => {
    expect(motionAt(1)).toEqual({ away: 0, height: 0 });
    const [die] = trayDice(rolled("d20", 13)).shown;
    const front = visibleFaces(die, randomThrow(), 0).reduce((a, b) => (a.normal[2] > b.normal[2] ? a : b));
    expect(front.value).toBe(13);
  });
});
