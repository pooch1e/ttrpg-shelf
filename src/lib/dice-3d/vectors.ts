/**
 * vectors — arithmetic on points and directions in 3D.
 *
 * Axes are x right, y up and z towards the viewer.
 */
export type Vec3 = readonly [number, number, number];

export const dot = (first: Vec3, second: Vec3) =>
  first[0] * second[0] + first[1] * second[1] + first[2] * second[2];
export const add = (first: Vec3, second: Vec3): Vec3 => [
  first[0] + second[0],
  first[1] + second[1],
  first[2] + second[2],
];
export const scale = ([x, y, z]: Vec3, by: number): Vec3 => [x * by, y * by, z * by];
export const subtract = (from: Vec3, amount: Vec3) => add(from, scale(amount, -1));
export const length = (vector: Vec3) => Math.sqrt(dot(vector, vector));
export const normalise = (vector: Vec3) => scale(vector, 1 / length(vector));
export const mean = (points: Vec3[]) => scale(points.reduce(add), 1 / points.length);
export const cross = (first: Vec3, second: Vec3): Vec3 => [
  first[1] * second[2] - first[2] * second[1],
  first[2] * second[0] - first[0] * second[2],
  first[0] * second[1] - first[1] * second[0],
];

/** Turns a point around an axis through the centre, by an angle in radians. */
export function rotate(point: Vec3, axis: Vec3, angle: number): Vec3 {
  const cosine = Math.cos(angle);
  const along = scale(axis, dot(axis, point) * (1 - cosine));
  return add(add(scale(point, cosine), scale(cross(axis, point), Math.sin(angle))), along);
}

export const DEGREE = Math.PI / 180;
