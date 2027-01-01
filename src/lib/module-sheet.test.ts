/**
 * Tests for module-sheet — what's open, and going straight to one module's
 * settings.
 */
import { beforeEach, describe, expect, it } from "vitest";
import { moduleSheet, showModuleSettings, toggleModule } from "./module-sheet.svelte";

beforeEach(() => Object.assign(moduleSheet, { openId: null, animate: false, settingsId: null }));

describe("toggleModule", () => {
  it("opens a module, replaces it with another and closes it", () => {
    toggleModule("notes");
    expect(moduleSheet.openId).toBe("notes");
    toggleModule("dice");
    expect(moduleSheet.openId).toBe("dice");
    toggleModule("dice");
    expect(moduleSheet.openId).toBeNull();
  });
});

describe("showModuleSettings", () => {
  it("shows the Add-ons screen at that module's settings", () => {
    toggleModule("assistant");
    showModuleSettings("assistant");
    expect(moduleSheet.openId).toBe("add-ons");
    expect(moduleSheet.settingsId).toBe("assistant");
  });

  it("is forgotten the next time the sheet is used", () => {
    showModuleSettings("assistant");
    toggleModule("dice");
    toggleModule("add-ons");
    expect(moduleSheet.openId).toBe("add-ons");
    expect(moduleSheet.settingsId).toBeNull();
  });
});
