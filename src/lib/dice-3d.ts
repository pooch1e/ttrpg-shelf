/**
 * dice-3d — the geometry and motion behind the rolling dice. It builds each
 * polyhedron, turns it so the rolled face points at the viewer, and gives its
 * pose at any moment of a roll. A roll is played backwards from its landing
 * pose, so it always ends on the number that `dice.ts` picked, without physics.
 *
 * Axes are x right, y up and z towards the viewer. Shapes fit a unit sphere.
 */
import type { Roll } from "./dice";

export type Vec3 = readonly [number, number, number];

export interface Face {
  /** Anticlockwise as seen from outside. */
  vertices: Vec3[];
  normal: Vec3;
  centre: Vec3;
  /** The direction the top of the numeral points in. */
  up: Vec3;
  /** The number this face stands for, from 1. */
  value: number;
}

export interface Shape {
  faces: Face[];
  /** Numeral height as a share of the die's radius. */
  numeral: number;
  /** How far the landed die leans, and towards which side, to show its depth. */
  lean: { angle: number; azimuth: number };
}

export interface TrayDie {
  /** The faces in their landing pose. */
  faces: Face[];
  landed: Face;
  numeral: number;
  label: (value: number) => string;
  kept: boolean;
}

export interface Throw {
  axis: Vec3;
  /** Radians turned over the whole roll. */
  spin: number;
}

export const MAX_TRAY_DICE = 5;
export const ROLL_MS = 900;
export const STAGGER_MS = 60;

const GOLDEN = (1 + Math.sqrt(5)) / 2;
const DEGREE = Math.PI / 180;
const SIGNS = [1, -1];

export const dot = (a: Vec3, b: Vec3) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const add = (a: Vec3, b: Vec3): Vec3 => [a[0] + b[0], a[1] + b[1], a[2] + b[2]];
const scale = (a: Vec3, by: number): Vec3 => [a[0] * by, a[1] * by, a[2] * by];
const subtract = (a: Vec3, b: Vec3) => add(a, scale(b, -1));
const length = (a: Vec3) => Math.sqrt(dot(a, a));
const normalise = (a: Vec3) => scale(a, 1 / length(a));
const mean = (points: Vec3[]) => scale(points.reduce(add), 1 / points.length);
export const cross = (a: Vec3, b: Vec3): Vec3 => [
  a[1] * b[2] - a[2] * b[1],
  a[2] * b[0] - a[0] * b[2],
  a[0] * b[1] - a[1] * b[0],
];

export function rotate(v: Vec3, axis: Vec3, angle: number): Vec3 {
  const cos = Math.cos(angle);
  const along = scale(axis, dot(axis, v) * (1 - cos));
  return add(add(scale(v, cos), scale(cross(axis, v), Math.sin(angle))), along);
}

/** The even permutations of a point, which the d12 and d20 are built from. */
const cycle = ([x, y, z]: Vec3): Vec3[] => [
  [x, y, z],
  [y, z, x],
  [z, x, y],
];

const AXES = SIGNS.flatMap((s) => cycle([s, 0, 0]));
const CUBE = SIGNS.flatMap((x) => SIGNS.flatMap((y) => SIGNS.map((z): Vec3 => [x, y, z])));
const TETRAHEDRON = CUBE.filter(([x, y, z]) => x * y * z > 0);
const ICOSAHEDRON = SIGNS.flatMap((a) => SIGNS.flatMap((b) => cycle([0, a, b * GOLDEN])));
const DODECAHEDRON = [
  ...CUBE,
  ...SIGNS.flatMap((a) => SIGNS.flatMap((b) => cycle([0, a * GOLDEN, b / GOLDEN]))),
];

// A d10's kites are only flat when its zigzag belt is this high.
const BELT = (1 - Math.cos(36 * DEGREE)) / (1 + Math.cos(36 * DEGREE));
const around = (step: number, z: number): Vec3 => [
  Math.cos(step * 36 * DEGREE),
  Math.sin(step * 36 * DEGREE),
  z,
];
const alternate = (step: number) => (step % 2 === 0 ? 1 : -1);
const STEPS = [...Array(10).keys()];
const D10_VERTICES: Vec3[] = [
  [0, 0, 1],
  [0, 0, -1],
  ...STEPS.map((step) => around(step, -alternate(step) * BELT)),
];
const D10_NORMALS = STEPS.map((step) => around(step, alternate(step) / (1 + BELT)));

/**
 * Finds each face from its direction: its corners are the vertices furthest
 * out that way. Opposite faces add up to one more than the number of sides.
 */
function solid(
  points: Vec3[],
  directions: Vec3[],
  { numeral, lean, upTo = "corner" }: Omit<Shape, "faces"> & { upTo?: "corner" | "edge" },
): Shape {
  const radius = Math.max(...points.map(length));
  const vertices = points.map((p) => scale(p, 1 / radius));
  const normals = directions.map(normalise);
  const values = numberFaces(normals);

  const faces = normals.map((normal, i): Face => {
    const reach = Math.max(...vertices.map((v) => dot(v, normal)));
    const corners = vertices.filter((v) => dot(v, normal) > reach - 1e-6);
    const centre = mean(corners);
    const start = normalise(subtract(corners[0], centre));
    const side = cross(normal, start);
    const turn = (v: Vec3) => Math.atan2(dot(subtract(v, centre), side), dot(subtract(v, centre), start));
    corners.sort((a, b) => turn(a) - turn(b));

    const furthest = corners.reduce((a, b) =>
      length(subtract(b, centre)) > length(subtract(a, centre)) + 1e-6 ? b : a,
    );
    const top = upTo === "edge" ? mean(corners.slice(0, 2)) : furthest;
    return { vertices: corners, normal, centre, up: normalise(subtract(top, centre)), value: values[i] };
  });
  return { faces, numeral, lean };
}

function numberFaces(normals: Vec3[]): number[] {
  const values: number[] = Array(normals.length).fill(0);
  let next = 1;
  normals.forEach((normal, i) => {
    if (values[i]) return;
    const opposite = normals.findIndex((n) => dot(n, normal) < -1 + 1e-6);
    const low = next++;
    if (opposite === -1) {
      values[i] = low;
      return;
    }
    const high = normals.length + 1 - low;
    [values[i], values[opposite]] = low % 2 ? [low, high] : [high, low];
  });
  return values;
}

export const SHAPES: Record<number, Shape> = {
  4: solid(TETRAHEDRON, TETRAHEDRON.map((v) => scale(v, -1)), {
    numeral: 0.62,
    lean: { angle: 30, azimuth: 30 },
  }),
  6: solid(CUBE, AXES, { numeral: 0.8, lean: { angle: 30, azimuth: 60 }, upTo: "edge" }),
  8: solid(AXES, CUBE, { numeral: 0.62, lean: { angle: 14, azimuth: 60 } }),
  10: solid(D10_VERTICES, D10_NORMALS, { numeral: 0.5, lean: { angle: 12, azimuth: 60 } }),
  12: solid(DODECAHEDRON, ICOSAHEDRON, { numeral: 0.5, lean: { angle: 14, azimuth: 60 } }),
  20: solid(ICOSAHEDRON, DODECAHEDRON, { numeral: 0.38, lean: { angle: 10, azimuth: 60 } }),
};

/** Turns every face so that `landed` points at the viewer, upright, then leans the die. */
export function land(shape: Shape, landed: Face): Face[] {
  const right = cross(landed.up, landed.normal);
  const azimuth = shape.lean.azimuth * DEGREE;
  const leanAxis: Vec3 = [Math.sin(azimuth), -Math.cos(azimuth), 0];
  const turn = (v: Vec3) =>
    rotate([dot(v, right), dot(v, landed.up), dot(v, landed.normal)], leanAxis, shape.lean.angle * DEGREE);
  return shape.faces.map((face) => mapFace(face, turn));
}

function mapFace(face: Face, turn: (v: Vec3) => Vec3): Face {
  return {
    value: face.value,
    vertices: face.vertices.map(turn),
    normal: turn(face.normal),
    centre: turn(face.centre),
    up: turn(face.up),
  };
}

function trayDie(
  sides: number,
  value: number,
  kept: boolean,
  label: (value: number) => string = String,
): TrayDie | undefined {
  const shape = SHAPES[sides];
  const index = shape?.faces.findIndex((f) => f.value === value) ?? -1;
  if (index === -1) return undefined;
  const faces = land(shape, shape.faces[index]);
  return { faces, landed: faces[index], numeral: shape.numeral, label, kept };
}

/** A d100 is rolled as two d10s, tens then units, where 00 and 0 make 100. */
function percentileDice(value: number, kept: boolean): (TrayDie | undefined)[] {
  return [
    trayDie(10, Math.floor(value / 10) % 10 || 10, kept, (v) => `${v % 10}0`),
    trayDie(10, value % 10 || 10, kept, (v) => String(v % 10)),
  ];
}

/**
 * The dice to show for a roll. `hidden` counts rolled dice left out, because
 * the tray is full or because no solid has that many sides.
 */
export function trayDice(roll: Roll): { shown: TrayDie[]; hidden: number } {
  const shown: TrayDie[] = [];
  let hidden = 0;
  for (const { term, dice } of roll.terms) {
    if (term.kind !== "dice") continue;
    for (const { value, kept } of dice) {
      const parts = term.sides === 100 ? percentileDice(value, kept) : [trayDie(term.sides, value, kept)];
      const solids = parts.filter((die) => die !== undefined);
      if (solids.length === parts.length && shown.length + solids.length <= MAX_TRAY_DICE) shown.push(...solids);
      else hidden++;
    }
  }
  return { shown, hidden };
}

export function randomThrow(random: () => number = Math.random): Throw {
  return {
    axis: normalise([0.6 + random() * 0.4, random() - 0.5, -0.3 - random() * 0.5]),
    spin: (2 + random()) * 2 * Math.PI,
  };
}

/**
 * Where a die is at `progress` (0 to 1) of its roll: `away` runs from 1 to 0 as
 * it slides in, and `height` is its bounce, from 1 down to 0.
 */
export function motionAt(progress: number): { away: number; height: number } {
  const left = 1 - Math.min(Math.max(progress, 0), 1);
  return {
    away: left ** 3,
    height: left === 0 ? 0 : left ** 2 * Math.abs(Math.cos(2.5 * Math.PI * (1 - left))),
  };
}

/** The faces the viewer can see with `away` of the spin still to go. */
export function visibleFaces(die: TrayDie, { axis, spin }: Throw, away: number): Face[] {
  const angle = -away * spin;
  const turn = (v: Vec3) => rotate(v, axis, angle);
  return die.faces.filter((f) => turn(f.normal)[2] > 1e-3).map((f) => mapFace(f, turn));
}
