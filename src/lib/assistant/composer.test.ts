/**
 * Tests for composer — nothing typed is lost, and choosing a word in another
 * script doesn't send a question half-written.
 */
import { describe, expect, it } from "vitest";
import { isSendKey, withOpening } from "./composer";

describe("withOpening", () => {
  it("keeps what's already typed", () => {
    expect(withOpening("Describe this place: ", "")).toBe("Describe this place: ");
    expect(withOpening("Describe this place: ", "the airlock")).toBe("Describe this place: the airlock");
  });

  it("replaces another opening instead of stacking them", () => {
    expect(withOpening("Invent an NPC: ", "Describe this place: the airlock")).toBe("Invent an NPC: the airlock");
    expect(withOpening("Invent an NPC: ", "Invent an NPC: ")).toBe("Invent an NPC: ");
  });
});

describe("isSendKey", () => {
  const enter = { key: "Enter", shiftKey: false, isComposing: false, keyCode: 13 };

  it("is Enter on its own", () => {
    expect(isSendKey(enter)).toBe(true);
    expect(isSendKey({ ...enter, shiftKey: true })).toBe(false);
    expect(isSendKey({ ...enter, key: "a", keyCode: 65 })).toBe(false);
  });

  it("isn't the Enter that accepts a suggested word", () => {
    expect(isSendKey({ ...enter, isComposing: true })).toBe(false);
    // Safari's engine says it has finished composing by then, but gives this code.
    expect(isSendKey({ ...enter, keyCode: 229 })).toBe(false);
  });
});
