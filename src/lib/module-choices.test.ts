/**
 * Tests for module-choices — defaults, saved and damaged choices, and what
 * turning a module off does to the open sheet and to other saved data.
 */
import { beforeEach, describe, expect, it, vi } from "vitest";

const STORAGE_KEY = "shelf.modules";
const dice = { id: "dice" };
const assistant = { id: "assistant", startsOff: true };

let storage: Map<string, string>;

/** Loads fresh copies of the modules, as a new launch of the app would. */
async function launch() {
  vi.resetModules();
  const { moduleSheet } = await import("./module-sheet.svelte.ts");
  return { moduleSheet, ...(await import("./module-choices.svelte.ts")) };
}

beforeEach(() => {
  storage = new Map();
  vi.stubGlobal("localStorage", {
    getItem: (key: string) => storage.get(key) ?? null,
    setItem: (key: string, value: string) => void storage.set(key, value),
  });
});

describe("defaults", () => {
  it("turns modules on unless they ask to start off", async () => {
    const { isModuleOn } = await launch();
    expect(isModuleOn(dice)).toBe(true);
    expect(isModuleOn(assistant)).toBe(false);
  });

  it("applies to a module added after other choices were saved", async () => {
    storage.set(STORAGE_KEY, '{"dice":false}');
    const { isModuleOn } = await launch();
    expect(isModuleOn({ id: "notes" })).toBe(true);
    expect(isModuleOn(assistant)).toBe(false);
  });

  it.each(["", "{", "null", "[false]", "7", '"dice"', '{"dice":"false"}', '{"dice":null}'])(
    "applies when the saved value is %j",
    async (saved) => {
      storage.set(STORAGE_KEY, saved);
      const { isModuleOn } = await launch();
      expect(isModuleOn(dice)).toBe(true);
    },
  );

  it("keeps only entries that are a plain on or off", async () => {
    const { parseChoices } = await launch();
    expect(parseChoices('{"dice":false,"notes":"no"}')).toEqual({ dice: false });
    expect(parseChoices("[false]")).toEqual({});
  });

  it("applies when storage is unavailable, and switching still works", async () => {
    const blocked = () => {
      throw new Error("blocked");
    };
    vi.stubGlobal("localStorage", { getItem: blocked, setItem: blocked });
    const { isModuleOn, setModuleOn } = await launch();
    expect(isModuleOn(dice)).toBe(true);
    setModuleOn("dice", false);
    expect(isModuleOn(dice)).toBe(false);
  });
});

describe("switching", () => {
  it("is remembered at the next launch, both ways", async () => {
    const firstLaunch = await launch();
    firstLaunch.setModuleOn("dice", false);
    firstLaunch.setModuleOn("assistant", true);
    const secondLaunch = await launch();
    expect(secondLaunch.isModuleOn(dice)).toBe(false);
    expect(secondLaunch.isModuleOn(assistant)).toBe(true);
  });

  it("closes the module that's open, and doesn't reopen it when turned back on", async () => {
    const { moduleSheet, setModuleOn } = await launch();
    moduleSheet.openId = "dice";
    setModuleOn("dice", false);
    expect(moduleSheet.openId).toBeNull();
    setModuleOn("dice", true);
    expect(moduleSheet.openId).toBeNull();
  });

  it("leaves any other open sheet alone", async () => {
    const { moduleSheet, setModuleOn } = await launch();
    moduleSheet.openId = "add-ons";
    setModuleOn("dice", false);
    expect(moduleSheet.openId).toBe("add-ons");
  });

  it("leaves the module's own data alone", async () => {
    storage.set("shelf.diceHistory", "[1]");
    const { setModuleOn } = await launch();
    setModuleOn("dice", false);
    expect(storage.get("shelf.diceHistory")).toBe("[1]");
  });
});
