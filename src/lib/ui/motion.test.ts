/**
 * Tests for motion — entrances follow the same curve as the CSS token
 * --ease-out, and changes made from the keyboard don't animate.
 */
import { describe, expect, it } from "vitest";
import { rise, slideIn } from "./motion";

const element = {} as Element;

/** Points on cubic-bezier(0.23, 1, 0.32, 1), the --ease-out token: time, then progress. */
const EASE_OUT_POINTS = [
  [0, 0],
  [0.25, 0.77],
  [0.5, 0.97],
  [1, 1],
];

describe.each([
  ["slideIn", slideIn],
  ["rise", rise],
])("%s", (_name, transition) => {
  it.each(EASE_OUT_POINTS)("at %d of its time has covered %d of its distance", (time, progress) => {
    expect(transition(element).easing?.(time)).toBeCloseTo(progress, 1);
  });
});

describe("slideIn", () => {
  it("is instant when asked not to animate", () => {
    expect(slideIn(element, { animate: false })).toEqual({ duration: 0 });
  });
});
