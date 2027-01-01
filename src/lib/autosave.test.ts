/**
 * Tests for autosave — a failed save is explained, cleared once one works, and
 * tried again before an editor is allowed to close.
 */
import { describe, expect, it } from "vitest";
import { createAutosave } from "./autosave.svelte";

/** A store that can be told to stop accepting saves. */
function createStore() {
  const store = {
    isFull: false,
    saved: [] as string[],
    async save(text: string) {
      if (store.isFull) throw "disk is full";
      store.saved.push(text);
    },
  };
  return store;
}

describe("createAutosave", () => {
  it("saves each change, and can then close", async () => {
    const store = createStore();
    const autosave = createAutosave(store.save, "This note isn't saved");
    autosave.save("Vault");
    expect(await autosave.finish()).toBe(true);
    expect(store.saved).toEqual(["Vault"]);
    expect(autosave.error).toBeNull();
  });

  it("can close when nothing was changed", async () => {
    expect(await createAutosave(createStore().save, "").finish()).toBe(true);
  });

  it("explains a failed save, and can't close while it keeps failing", async () => {
    const store = createStore();
    store.isFull = true;
    const autosave = createAutosave(store.save, "This note isn't saved");
    autosave.save("Vault");
    expect(await autosave.finish()).toBe(false);
    expect(autosave.error).toBe("This note isn't saved: disk is full");
  });

  it("tries the last change again before closing", async () => {
    const store = createStore();
    store.isFull = true;
    const autosave = createAutosave(store.save, "This note isn't saved");
    autosave.save("Vault");
    await autosave.finish();
    store.isFull = false;
    expect(await autosave.finish()).toBe(true);
    expect(store.saved).toEqual(["Vault"]);
    expect(autosave.error).toBeNull();
  });
});
