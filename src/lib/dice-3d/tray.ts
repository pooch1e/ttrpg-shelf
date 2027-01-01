/**
 * tray — which dice to show for a roll, each turned so the number that
 * `dice.ts` picked faces the camera.
 */
import type { Roll } from "../dice";
import { SHAPES, mapFace, type Face, type Shape } from "./solids";
import { DEGREE, cross, dot, rotate, type Vec3 } from "./vectors";

export interface TrayDie {
  /** The faces in their landing pose. */
  faces: Face[];
  landed: Face;
  numeral: number;
  label: (value: number) => string;
  kept: boolean;
}

export const MAX_TRAY_DICE = 6;

/** Turns every face so that `landed` points at the camera, upright, then leans the die. */
export function land(shape: Shape, landed: Face): Face[] {
  const right = cross(landed.up, landed.normal);
  const turn = (point: Vec3) =>
    rotate([dot(point, right), dot(point, landed.up), dot(point, landed.normal)], [1, 0, 0], shape.lean * DEGREE);
  return shape.faces.map((face) => mapFace(face, turn));
}

function trayDie(
  sides: number,
  value: number,
  kept: boolean,
  label: (value: number) => string = String,
): TrayDie | undefined {
  const shape = SHAPES[sides];
  const index = shape?.faces.findIndex((face) => face.value === value) ?? -1;
  if (index === -1) return undefined;
  const faces = land(shape, shape.faces[index]);
  return { faces, landed: faces[index], numeral: shape.numeral, label, kept };
}

/** A d100 is rolled as two d10s, tens then units, where 00 and 0 make 100. */
function percentileDice(value: number, kept: boolean): (TrayDie | undefined)[] {
  return [
    trayDie(10, Math.floor(value / 10) % 10 || 10, kept, (faceValue) => `${faceValue % 10}0`),
    trayDie(10, value % 10 || 10, kept, (faceValue) => String(faceValue % 10)),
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
