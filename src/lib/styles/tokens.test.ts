/**
 * Contrast tests for tokens.css — reads the shipped values and checks every
 * text, tag and focus colour against WCAG AA in both themes, on each surface
 * it appears on. Several source colours failed this, which is why they differ.
 */
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { TAG_COLOURS } from "../tag-colour";

type Rgba = [number, number, number, number];

const css = readFileSync(new URL("./tokens.css", import.meta.url), "utf8");
const themes = ["light", "dark"] as const;

function parse(colour: string): Rgba {
  if (colour.startsWith("#")) {
    const pairs = colour.slice(1).match(/../g)!.map((hex) => Number.parseInt(hex, 16));
    return [pairs[0], pairs[1], pairs[2], (pairs[3] ?? 255) / 255];
  }
  const [r, g, b, a = 1] = colour.match(/[\d.]+/g)!.map(Number);
  return [r, g, b, a];
}

function token(name: string, theme: (typeof themes)[number]): Rgba {
  const value = new RegExp(`--${name}: ([^;]+);`).exec(css)?.[1];
  if (!value) throw new Error(`No token --${name}`);
  const pair = /^light-dark\((.+?), ((?:#|rgb).+)\)$/.exec(value);
  return parse(pair ? pair[theme === "light" ? 1 : 2] : value);
}

const over = (top: Rgba, under: Rgba): Rgba => [
  ...([0, 1, 2].map((i) => top[i] * top[3] + under[i] * (1 - top[3])) as [number, number, number]),
  1,
];

function luminance([r, g, b]: Rgba): number {
  const [lr, lg, lb] = [r, g, b].map((c) => {
    const v = c / 255;
    return v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4;
  });
  return 0.2126 * lr + 0.7152 * lg + 0.0722 * lb;
}

function contrast(foreground: string, surfaces: string[], theme: (typeof themes)[number]): number {
  const background = surfaces.map((s) => token(s, theme)).reduce((under, top) => over(top, under));
  const [a, b] = [luminance(over(token(foreground, theme), background)), luminance(background)];
  return (Math.max(a, b) + 0.05) / (Math.min(a, b) + 0.05);
}

const TEXT_PAIRS: [string, string[]][] = [
  ...["text", "text-2", "text-3"].flatMap((text): [string, string[]][] => [
    [text, ["bg-page"]],
    [text, ["bg-side"]],
    [text, ["bg-field"]],
  ]),
  ["text", ["bg-side", "hover"]],
  ["text-2", ["bg-side", "hover"]],
  ["text-2", ["bg-page", "row-selected"]],
  ["text", ["btn-bg"]],
  ["text", ["btn-active"]],
  ["on-accent", ["accent"]],
  ["on-accent", ["accent-hover"]],
  ["on-accent", ["accent-active"]],
  ["accent-text", ["bg-page"]],
  ["accent-text", ["bg-side", "accent-soft"]],
  ["danger-text", ["bg-page", "danger-soft"]],
  ["danger-text", ["bg-side", "danger-soft"]],
  ["danger-text", ["bg-side", "danger-soft-hover"]],
  ["text", ["bg-page", "danger-soft"]],
  ["toast-text", ["toast-bg"]],
  ...TAG_COLOURS.flatMap((colour): [string, string[]][] =>
    [["bg-page"], ["bg-side"], ["bg-page", "row-selected"], ["bg-page", "hover"]].map((under) => [
      `tag-${colour}-text`,
      [...under, `tag-${colour}-bg`],
    ]),
  ),
];

describe("dice stage", () => {
  it.each(["stage-text", "stage-text-2"])("%s is readable on it", (text) => {
    for (const surface of ["stage-bg", "stage-bg-deep"]) {
      expect(contrast(text, [surface], "dark")).toBeGreaterThanOrEqual(4.5);
    }
  });
});

describe.each(themes)("%s theme", (theme) => {
  it.each(TEXT_PAIRS)("%s is readable on %j", (text, surfaces) => {
    expect(contrast(text, surfaces, theme)).toBeGreaterThanOrEqual(4.5);
  });

  it.each([
    ["accent-text", "bg-page"],
    ["accent-text", "bg-side"],
    ["line-check", "bg-page"],
    ["line-check", "bg-side"],
    ["accent", "bg-side"],
  ])("%s stands out from %s", (edge, surface) => {
    expect(contrast(edge, [surface], theme)).toBeGreaterThanOrEqual(3);
  });
});
