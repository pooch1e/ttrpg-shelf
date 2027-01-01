/**
 * actions — runs something that can fail, such as a call to the database, and
 * keeps the message of the last failure for a component to show.
 */
import { errorMessage } from "#lib/api.ts";

export function createActionRunner() {
  let error = $state<string | null>(null);

  return {
    /** What went wrong with the last action, or null if it worked. */
    get error() {
      return error;
    },
    async run(action: () => Promise<void>) {
      error = null;
      try {
        await action();
      } catch (failure) {
        error = errorMessage(failure);
      }
    },
  };
}
