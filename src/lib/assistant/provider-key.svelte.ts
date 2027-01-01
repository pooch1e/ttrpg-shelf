/**
 * provider-key — whether a provider has a key saved, and whether it works. The
 * key itself is passed straight on and never kept here.
 */
import { checkProviderKey, hasProviderKey, removeProviderKey, saveProviderKey } from "#lib/api.ts";
import { describeProblem, type Problem } from "#lib/assistant/problems.ts";
import type { Provider } from "#lib/assistant/providers.ts";

export type KeyState = "loading" | "missing" | "saved" | "testing" | "works";

export function createProviderKey(provider: Pick<Provider, "id" | "name">) {
  let state = $state<KeyState>("loading");
  let problem = $state.raw<Problem | null>(null);

  /** Runs one step, and keeps what went wrong to show. True if it worked. */
  async function attempt(step: () => Promise<void>): Promise<boolean> {
    problem = null;
    try {
      await step();
      return true;
    } catch (failure) {
      problem = describeProblem(failure, provider);
      return false;
    }
  }

  async function test(model: string) {
    state = "testing";
    const isWorking = await attempt(() => checkProviderKey(provider.id, model));
    state = isWorking ? "works" : "saved";
  }

  return {
    get state() {
      return state;
    },
    get problem() {
      return problem;
    },
    load: () =>
      attempt(async () => {
        state = (await hasProviderKey(provider.id)) ? "saved" : "missing";
      }),
    /** Sends a tiny message with the saved key. */
    test,
    /** Saves a key in place of any other, and tests it. True if it was saved. */
    async save(key: string, model: string): Promise<boolean> {
      const isSaved = await attempt(() => saveProviderKey(provider.id, key));
      if (isSaved) await test(model);
      return isSaved;
    },
    remove: () =>
      attempt(async () => {
        await removeProviderKey(provider.id);
        state = "missing";
      }),
  };
}
