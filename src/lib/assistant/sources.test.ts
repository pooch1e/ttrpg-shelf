/**
 * Tests for sources — what was sent is counted, and what wasn't is never hidden.
 */
import { describe, expect, it } from "vitest";
import type { Sources } from "#lib/api.ts";
import { listSources, summariseSources } from "./sources";

const NOTHING: Sources = { hasBrief: false, characters: [], recaps: [], notes: [], leftOut: [], earlierLeftOut: 0 };

const EVERYTHING: Sources = {
  hasBrief: true,
  characters: ["Ilse", "Okafor"],
  recaps: ["Session 1 recap for players"],
  notes: ["Vault door", "Untitled note"],
  leftOut: ["House rules"],
  earlierLeftOut: 2,
};

describe("summariseSources", () => {
  it("counts each kind and what was left out", () => {
    expect(summariseSources(EVERYTHING)).toBe("Used: brief, 2 characters, 1 recap, 2 notes. 3 left out");
  });

  it("leaves out what there's none of", () => {
    expect(summariseSources({ ...NOTHING, notes: ["Vault door"] })).toBe("Used: 1 note");
  });

  it("says so when nothing went with the question", () => {
    expect(summariseSources(NOTHING)).toBe("Used: only your question");
  });
});

describe("listSources", () => {
  it("names everything under its own heading", () => {
    expect(listSources(EVERYTHING)).toEqual([
      { heading: "Characters", titles: ["Ilse", "Okafor"] },
      { heading: "Recaps", titles: ["Session 1 recap for players"] },
      { heading: "Notes", titles: ["Vault door", "Untitled note"] },
      { heading: "Left out to save space", titles: ["House rules", "2 earlier questions"] },
    ]);
  });

  it("has no empty headings", () => {
    expect(listSources(NOTHING)).toEqual([]);
    expect(listSources({ ...NOTHING, earlierLeftOut: 1 })).toEqual([
      { heading: "Left out to save space", titles: ["1 earlier question"] },
    ]);
  });
});
