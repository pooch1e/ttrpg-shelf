/**
 * dice-render — paints one die on a canvas as smoky violet glass: far edges
 * showing through, facets lit from above, bright bevels and engraved serif
 * numerals. The material's colours live here, not in tokens.css, because they
 * are mixed per facet and never change with the theme.
 */
import {
  cross,
  dot,
  facesAt,
  facesCamera,
  project,
  type Face,
  type Throw,
  type TrayDie,
  type Vec3,
} from "./dice-3d";

export interface DieView {
  x: number;
  y: number;
  radius: number;
  /** Share of the spin still to go. */
  left: number;
  /** Brightness of the landing flash, from 0 to 1. */
  flash: number;
  opacity: number;
}

type Colour = readonly [number, number, number];

const SHADOW: Colour = [24, 19, 42];
const BODY: Colour = [92, 84, 128];
const SHEEN: Colour = [178, 170, 208];
const EDGE = "rgb(214 207 240";
const GLOW = "rgb(150 130 220";
const NUMERAL_FONT = '"Palatino", "Palatino Linotype", "Book Antiqua", "Times New Roman", serif';

const unit = (v: Vec3): Vec3 => {
  const size = Math.sqrt(dot(v, v));
  return [v[0] / size, v[1] / size, v[2] / size];
};
const LIGHT = unit([-0.25, 0.75, 0.65]);
const HIGHLIGHT = unit([LIGHT[0], LIGHT[1], LIGHT[2] + 1]);

/** Runs from shadow at 0, through the body colour at 0.5, to sheen at 1. */
function glass(level: number, alpha: number): string {
  const at = Math.min(Math.max(level, 0), 1) * 2;
  const [from, to, mix] = at < 1 ? [SHADOW, BODY, at] : [BODY, SHEEN, at - 1];
  const [r, g, b] = from.map((c, i) => Math.round(c + (to[i] - c) * mix));
  return `rgb(${r} ${g} ${b} / ${alpha})`;
}

function trace(ctx: CanvasRenderingContext2D, face: Face, radius: number) {
  ctx.beginPath();
  for (const vertex of face.vertices) {
    const [x, y] = project(vertex);
    ctx.lineTo(x * radius, y * radius);
  }
  ctx.closePath();
}

function paintFacet(ctx: CanvasRenderingContext2D, face: Face, radius: number) {
  const level = 0.12 + 0.48 * Math.max(dot(face.normal, LIGHT), 0);
  const glint = Math.max(dot(face.normal, HIGHLIGHT), 0) ** 24 * 0.22;
  const heights = face.vertices.map((v) => project(v)[1] * radius);
  const fill = ctx.createLinearGradient(0, Math.min(...heights), 0, Math.max(...heights));
  fill.addColorStop(0, glass(level + glint + 0.14, 0.92));
  fill.addColorStop(1, glass(level + glint - 0.08, 0.86));

  trace(ctx, face, radius);
  ctx.fillStyle = fill;
  ctx.fill();

  ctx.save();
  ctx.clip();
  ctx.strokeStyle = `${EDGE} / 0.16)`;
  ctx.lineWidth = radius * 0.13;
  ctx.stroke();
  ctx.restore();

  ctx.strokeStyle = `${EDGE} / ${0.35 + 0.4 * Math.max(face.normal[2], 0)})`;
  ctx.lineWidth = Math.max(radius * 0.018, 0.6);
  ctx.stroke();
}

function paintNumeral(ctx: CanvasRenderingContext2D, face: Face, die: TrayDie, radius: number, flash: number) {
  const right = cross(face.up, face.normal);
  const [x, y] = project(face.centre);
  // Over a numeral's width perspective is nearly flat, so a sheared copy of the text is enough.
  const step = 0.1;
  const along = (v: Vec3): [number, number] => {
    const [px, py] = project([
      face.centre[0] + v[0] * step,
      face.centre[1] + v[1] * step,
      face.centre[2] + v[2] * step,
    ]);
    return [(px - x) / step, (py - y) / step];
  };
  const [rx, ry] = along(right);
  const [ux, uy] = along(face.up);
  const label = die.label(face.value);
  const size = die.numeral * radius;

  ctx.save();
  ctx.transform(rx, ry, -ux, -uy, x * radius, y * radius);
  ctx.font = `600 ${size}px ${NUMERAL_FONT}`;
  ctx.textAlign = "center";
  const { actualBoundingBoxAscent: ascent, actualBoundingBoxDescent: descent } = ctx.measureText(label);
  const baseline = (ascent - descent) / 2;
  const facing = Math.max(face.normal[2], 0);

  ctx.fillStyle = `rgb(12 8 26 / ${0.7 * facing})`;
  ctx.fillText(label, 0, baseline - size * 0.045);
  if (flash > 0 && face.value === die.landed.value) {
    ctx.shadowColor = `rgb(225 214 255 / ${flash})`;
    ctx.shadowBlur = size * 0.9;
  }
  ctx.fillStyle = `rgb(244 240 255 / ${0.25 + 0.75 * facing})`;
  ctx.fillText(label, 0, baseline);
  if (label === "6" || label === "9") ctx.fillRect(-size * 0.2, baseline + size * 0.1, size * 0.4, size * 0.06);
  ctx.restore();
}

function paintGlow(ctx: CanvasRenderingContext2D, radius: number, flash: number) {
  const reach = radius * 1.25;
  const glow = ctx.createRadialGradient(0, 0, radius * 0.5, 0, 0, reach);
  glow.addColorStop(0, `${GLOW} / ${0.3 + 0.55 * flash})`);
  glow.addColorStop(1, `${GLOW} / 0)`);
  ctx.fillStyle = glow;
  ctx.fillRect(-reach, -reach, reach * 2, reach * 2);
}

export function paintDie(ctx: CanvasRenderingContext2D, die: TrayDie, spin: Throw, view: DieView) {
  const { radius, flash } = view;
  const faces = facesAt(die, spin, view.left);
  const near = faces.filter(facesCamera);

  ctx.save();
  ctx.translate(view.x, view.y);
  ctx.globalAlpha = view.opacity;
  ctx.lineJoin = "round";
  paintGlow(ctx, radius, flash);
  for (const face of near) paintFacet(ctx, face, radius);

  ctx.strokeStyle = `${EDGE} / 0.07)`;
  ctx.lineWidth = Math.max(radius * 0.015, 0.5);
  for (const face of faces) {
    if (near.includes(face)) continue;
    trace(ctx, face, radius);
    ctx.stroke();
  }

  for (const face of near) paintNumeral(ctx, face, die, radius, flash);
  ctx.restore();
}
