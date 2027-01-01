/**
 * Tests for provider-key — saving tests the key at once, and a failed test
 * doesn't lose it.
 */
import { beforeEach, describe, expect, it, vi } from "vitest";
import * as api from "#lib/api.ts";
import { createProviderKey } from "./provider-key.svelte";

vi.mock("#lib/api.ts", async (importOriginal) => ({
  ...(await importOriginal<typeof api>()),
  hasProviderKey: vi.fn(async () => false),
  saveProviderKey: vi.fn(async () => {}),
  removeProviderKey: vi.fn(async () => {}),
  checkProviderKey: vi.fn(async () => {}),
}));

const claude = { id: "claude", name: "Claude" } as const;

beforeEach(() => vi.clearAllMocks());

describe("createProviderKey", () => {
  it("finds out whether there's a key", async () => {
    const key = createProviderKey(claude);
    expect(key.state).toBe("loading");
    await key.load();
    expect(key.state).toBe("missing");
    vi.mocked(api.hasProviderKey).mockResolvedValueOnce(true);
    await key.load();
    expect(key.state).toBe("saved");
  });

  it("saves a key and tests it", async () => {
    let finishCheck = () => {};
    vi.mocked(api.checkProviderKey).mockReturnValueOnce(new Promise((resolve) => (finishCheck = resolve)));
    const key = createProviderKey(claude);
    await key.load();
    const saving = key.save("secret", "some-model");
    await vi.waitFor(() => expect(key.state).toBe("testing"));
    finishCheck();
    expect(await saving).toBe(true);
    expect(key.state).toBe("works");
    expect(api.saveProviderKey).toHaveBeenCalledExactlyOnceWith("claude", "secret");
    expect(api.checkProviderKey).toHaveBeenCalledExactlyOnceWith("claude", "some-model");
  });

  it("keeps a saved key that fails its test, and says why", async () => {
    vi.mocked(api.checkProviderKey).mockRejectedValueOnce({ kind: "offline" });
    const key = createProviderKey(claude);
    expect(await key.save("secret", "some-model")).toBe(true);
    expect(key.state).toBe("saved");
    expect(key.problem?.text).toContain("Couldn't reach Claude");
    await key.test("some-model");
    expect(key.state).toBe("works");
    expect(key.problem).toBeNull();
  });

  it("doesn't test a key that wasn't saved", async () => {
    vi.mocked(api.saveProviderKey).mockRejectedValueOnce({ kind: "keychain", detail: "locked" });
    const key = createProviderKey(claude);
    await key.load();
    expect(await key.save("secret", "some-model")).toBe(false);
    expect(key.state).toBe("missing");
    expect(key.problem?.text).toBe("The keychain couldn't be used: locked");
    expect(api.checkProviderKey).not.toHaveBeenCalled();
  });

  it("removes a key", async () => {
    const key = createProviderKey(claude);
    await key.save("secret", "some-model");
    await key.remove();
    expect(key.state).toBe("missing");
    expect(api.removeProviderKey).toHaveBeenCalledExactlyOnceWith("claude");
  });

  it("still has the key when removing it fails", async () => {
    vi.mocked(api.removeProviderKey).mockRejectedValueOnce({ kind: "keychain", detail: "locked" });
    const key = createProviderKey(claude);
    await key.save("secret", "some-model");
    await key.remove();
    expect(key.state).toBe("works");
    expect(key.problem?.text).toBe("The keychain couldn't be used: locked");
  });
});
