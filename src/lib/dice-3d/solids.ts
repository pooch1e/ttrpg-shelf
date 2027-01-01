/**
 * solids — the geometry of each die: its faces, numbered as on a real one.
 * Shapes fit a unit sphere.
 */
import { DEGREE, cross, dot, length, mean, normalise, scale, subtract, type Vec3 } from "./vectors";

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
  /**
   * Degrees the landed die tips forwards, or back if negative. Most dice show
   * their depth head-on, but a d4 or d6 would look like a flat tile.
   */
  lean: number;
}

const GOLDEN = (1 + Math.sqrt(5)) / 2;
const SIGNS = [1, -1];

/** The even permutations of a point, which the d12 and d20 are built from. */
const cycle = ([x, y, z]: Vec3): Vec3[] => [
  [x, y, z],
  [y, z, x],
  [z, x, y],
];

const AXES = SIGNS.flatMap((sign) => cycle([sign, 0, 0]));
const CUBE = SIGNS.flatMap((x) => SIGNS.flatMap((y) => SIGNS.map((z): Vec3 => [x, y, z])));
const TETRAHEDRON = CUBE.filter(([x, y, z]) => x * y * z > 0);
const ICOSAHEDRON = SIGNS.flatMap((y) => SIGNS.flatMap((z) => cycle([0, y, z * GOLDEN])));
const DODECAHEDRON = [
  ...CUBE,
  ...SIGNS.flatMap((y) => SIGNS.flatMap((z) => cycle([0, y * GOLDEN, z / GOLDEN]))),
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
  const vertices = points.map((point) => scale(point, 1 / radius));
  const normals = directions.map(normalise);
  const values = numberFaces(normals);

  const faces = normals.map((normal, index): Face => {
    const reach = Math.max(...vertices.map((vertex) => dot(vertex, normal)));
    const corners = vertices.filter((vertex) => dot(vertex, normal) > reach - 1e-6);
    const centre = mean(corners);
    const start = normalise(subtract(corners[0], centre));
    const side = cross(normal, start);
    const angleOf = (corner: Vec3) => {
      const outwards = subtract(corner, centre);
      return Math.atan2(dot(outwards, side), dot(outwards, start));
    };
    corners.sort((first, second) => angleOf(first) - angleOf(second));

    const distance = (corner: Vec3) => length(subtract(corner, centre));
    const furthest = corners.reduce((best, corner) => (distance(corner) > distance(best) + 1e-6 ? corner : best));
    const top = upTo === "edge" ? mean(corners.slice(0, 2)) : furthest;
    return { vertices: corners, normal, centre, up: normalise(subtract(top, centre)), value: values[index] };
  });
  return { faces, numeral, lean };
}

function numberFaces(normals: Vec3[]): number[] {
  const values: number[] = Array(normals.length).fill(0);
  let next = 1;
  normals.forEach((normal, index) => {
    if (values[index]) return;
    const opposite = normals.findIndex((other) => dot(other, normal) < -1 + 1e-6);
    const low = next++;
    if (opposite === -1) {
      values[index] = low;
      return;
    }
    const high = normals.length + 1 - low;
    [values[index], values[opposite]] = low % 2 ? [low, high] : [high, low];
  });
  return values;
}

export const SHAPES: Record<number, Shape> = {
  4: solid(TETRAHEDRON, TETRAHEDRON.map((corner) => scale(corner, -1)), {
    numeral: 0.62,
    lean: -34,
  }),
  6: solid(CUBE, AXES, { numeral: 0.8, lean: 20, upTo: "edge" }),
  8: solid(AXES, CUBE, { numeral: 0.62, lean: 0 }),
  10: solid(D10_VERTICES, D10_NORMALS, { numeral: 0.5, lean: 0 }),
  12: solid(DODECAHEDRON, ICOSAHEDRON, { numeral: 0.5, lean: 0 }),
  20: solid(ICOSAHEDRON, DODECAHEDRON, { numeral: 0.38, lean: 0 }),
};

/** The same face after moving every point and direction on it. */
export function mapFace(face: Face, turn: (point: Vec3) => Vec3): Face {
  return {
    value: face.value,
    vertices: face.vertices.map(turn),
    normal: turn(face.normal),
    centre: turn(face.centre),
    up: turn(face.up),
  };
}
