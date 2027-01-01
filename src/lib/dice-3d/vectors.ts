/**
 * vectors — arithmetic on points and directions in 3D.
 *
 * Axes are x right, y up and z towards the viewer.
 */
export type Vec3 = readonly [number, number, number];

export const dot = (a: Vec3, b: Vec3) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
export const add = (a: Vec3, b: Vec3): Vec3 => [a[0] + b[0], a[1] + b[1], a[2] + b[2]];
export const scale = (a: Vec3, by: number): Vec3 => [a[0] * by, a[1] * by, a[2] * by];
export const subtract = (a: Vec3, b: Vec3) => add(a, scale(b, -1));
export const length = (a: Vec3) => Math.sqrt(dot(a, a));
export const normalise = (a: Vec3) => scale(a, 1 / length(a));
export const mean = (points: Vec3[]) => scale(points.reduce(add), 1 / points.length);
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

export const DEGREE = Math.PI / 180;
