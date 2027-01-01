/**
 * spin — the motion of a rolling die. A spin is played backwards from its
 * landing pose, so it always ends on the number that `dice.ts` picked, without
 * physics.
 */
import { mapFace, type Face } from "./solids";
import type { TrayDie } from "./tray";
import { normalise, rotate, type Vec3 } from "./vectors";

export interface Throw {
  /** Two turns applied one after the other, so the die tumbles instead of wheeling. */
  turns: { axis: Vec3; angle: number }[];
}

export const ROLL_MS = 1200;
export const STAGGER_MS = 80;

export function randomThrow(random: () => number = Math.random): Throw {
  const side = random() < 0.5 ? -1 : 1;
  return {
    turns: [
      { axis: normalise([1, random() - 0.5, 0]), angle: (2 + random()) * 2 * Math.PI },
      { axis: normalise([random() - 0.5, side, 0.3]), angle: (1 + random()) * 2 * Math.PI },
    ],
  };
}

/** How much of the spin is left at `progress` (0 to 1): fast at first, then easing onto the face. */
export function spinLeft(progress: number): number {
  return (1 - Math.min(Math.max(progress, 0), 1)) ** 3;
}

/** The die's faces with `left` of its spin still to go. */
export function facesAt(die: TrayDie, { turns }: Throw, left: number): Face[] {
  if (left === 0) return die.faces;
  const turn = (start: Vec3) =>
    turns.reduce((point, { axis, angle }) => rotate(point, axis, -left * angle), start);
  return die.faces.map((face) => mapFace(face, turn));
}
