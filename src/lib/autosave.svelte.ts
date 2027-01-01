/**
 * autosave — what an editor needs to save as you type: it sends each change,
 * explains a save that failed, and says whether it's safe to close.
 */
import { errorMessage } from "#lib/api.ts";
import { createSaver, savesFinished } from "#lib/saver.ts";

/** `failure` starts the error message, such as "This note isn't saved". */
export function createAutosave<Value>(save: (value: Value) => Promise<unknown>, failure: string) {
  let error = $state<string | null>(null);
  let retry = () => {};

  const queueSave = createSaver(save, (problem) => {
    error = problem === null ? null : `${failure}: ${errorMessage(problem)}`;
  });

  return {
    /** Why the last change isn't saved, or null if it is. */
    get error() {
      return error;
    },
    save(value: Value) {
      retry = () => queueSave(value);
      queueSave(value);
    },
    /** Waits for every change to be saved, trying a failed one again. False if it still fails. */
    async finish(): Promise<boolean> {
      await savesFinished();
      if (error !== null) retry();
      await savesFinished();
      return error === null;
    },
  };
}
