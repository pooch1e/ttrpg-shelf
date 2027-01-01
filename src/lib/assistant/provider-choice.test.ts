/**
 * Tests for provider-choice — the defaults, what's remembered, and damaged or
 * outdated saved choices.
 */
import { beforeEach, describe, expect, it, vi } from "vitest";

const STORAGE_KEY = "shelf.assistant";
let storage: Map<string, string>;

/** Loads a fresh copy, as a new launch of the app would. */
function launch() {
  vi.resetModules();
  return import("./provider-choice.svelte.ts");
}

beforeEach(() => {
  storage = new Map();
  vi.stubGlobal("localStorage", {
    getItem: (key: string) => storage.get(key) ?? null,
    setItem: (key: string, value: string) => void storage.set(key, value),
  });
});

describe("provider choice", () => {
  it("starts with Claude's cheapest model", async () => {
    const { chosenProvider, chosenModel } = await launch();
    expect(chosenProvider().name).toBe("Claude");
    expect(chosenModel()).toBe("claude-haiku-5-5");
  });

  it("remembers the provider, and a model for each", async () => {
    const first = await launch();
    first.chooseModel("claude-sonnet-5-6");
    first.chooseProvider("deepseek");
    expect(first.chosenModel()).toBe("deepseek-flash");

    const second = await launch();
    expect(second.chosenProvider().name).toBe("DeepSeek");
    second.chooseProvider("claude");
    expect(second.chosenModel()).toBe("claude-sonnet-5-6");
  });

  it("falls back to the cheapest when a saved model is no longer offered", async () => {
    storage.set(STORAGE_KEY, '{"provider":"claude","models":{"claude":"claude-2"}}');
    const { chosenModel } = await launch();
    expect(chosenModel()).toBe("claude-haiku-5-5");
  });

  it.each(["", "nonsense", "null", "[]", '{"provider":"acme"}', '{"provider":"constructor"}', '{"models":7}'])(
    "ignores the damaged choice %j",
    async (saved) => {
      storage.set(STORAGE_KEY, saved);
      const { chosenProvider, chosenModel } = await launch();
      expect(chosenProvider().name).toBe("Claude");
      expect(chosenModel()).toBe("claude-haiku-5-5");
    },
  );

  it("still works when nothing can be stored", async () => {
    vi.stubGlobal("localStorage", undefined);
    const { chooseProvider, chosenProvider } = await launch();
    chooseProvider("deepseek");
    expect(chosenProvider().name).toBe("DeepSeek");
  });
});
