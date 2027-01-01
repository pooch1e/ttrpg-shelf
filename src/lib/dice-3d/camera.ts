/**
 * camera — what the viewer sees of a die: which faces, and where on screen.
 */
import type { Face } from "./solids";
import { dot, type Vec3 } from "./vectors";

/** How far the camera is from a die's centre, in die radii. */
export const CAMERA = 5;

/** Whether the camera sees the outside of a face, allowing for perspective. */
export function facesCamera({ normal, centre }: Face): boolean {
  return normal[2] * CAMERA > dot(normal, centre);
}

/** Where a point lands on screen, in die radii from the die's centre, with y down. */
export function project([x, y, z]: Vec3): [number, number] {
  const nearness = CAMERA / (CAMERA - z);
  return [x * nearness, -y * nearness];
}
