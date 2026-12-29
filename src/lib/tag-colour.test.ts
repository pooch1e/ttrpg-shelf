/**
 * Tests for tag-colour — colours are steady, ignore case, and spread out.
 */
import { describe, expect, it } from "vitest";
import { TAG_COLOURS, tagColour } from "./tag-colour";

describe("tagColour", () => {
  it("gives the same tag the same colour, whatever its case or padding", () => {
    expect(tagColour("Mothership")).toBe(tagColour("mothership"));
    expect(tagColour("  core rules ")).toBe(tagColour("core rules"));
  });

  it("always returns a colour from the palette", () => {
    for (const name of ["", "é", "🐉", "a very long tag name with many words"]) {
      expect(TAG_COLOURS).toContain(tagColour(name));
    }
  });

  it("uses the whole palette over many tags", () => {
    const used = new Set(Array.from({ length: 200 }, (_, i) => tagColour(`tag ${i}`)));
    expect(used.size).toBe(TAG_COLOURS.length);
  });
});
