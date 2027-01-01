/**
 * Tests for characters — copies are independent, and list summaries cope with
 * half-filled characters.
 */
import { describe, expect, it } from "vitest";
import type { Character } from "./api";
import { UNNAMED_CHARACTER, copyCharacter, summariseCharacter } from "./characters";

const marine: Character = {
  id: 1,
  campaignId: 1,
  name: "Okafor",
  player: "Sam",
  stats: [
    { label: "Class", value: "Marine" },
    { label: "Armour", value: "" },
    { label: "", value: "lucky" },
  ],
  sections: [{ title: "Inventory", body: "Flamethrower" }],
};

describe("copyCharacter", () => {
  it("copies everything but the id, and shares nothing", () => {
    const copy = copyCharacter(marine);
    expect(copy).toEqual({
      name: "Okafor (copy)",
      player: "Sam",
      stats: marine.stats,
      sections: marine.sections,
    });
    copy.stats[0].value = "Android";
    copy.sections[0].body = "";
    expect(marine.stats[0].value).toBe("Marine");
    expect(marine.sections[0].body).toBe("Flamethrower");
  });

  it("names the copy of an unnamed character", () => {
    expect(copyCharacter({ ...marine, name: "" }).name).toBe(`${UNNAMED_CHARACTER} (copy)`);
  });
});

describe("summariseCharacter", () => {
  it("lists the player and the stats that have values", () => {
    expect(summariseCharacter(marine)).toBe("Sam · Class Marine · lucky");
    expect(summariseCharacter({ ...marine, player: "", stats: [] })).toBe("");
  });

  it("stops after four stats", () => {
    const stats = ["STR", "DEX", "CON", "INT", "WIS"].map((label) => ({ label, value: "10" }));
    expect(summariseCharacter({ ...marine, player: "", stats })).toBe("STR 10 · DEX 10 · CON 10 · INT 10");
  });
});
