/**
 * saver — saves text as it's typed, with no delay and no Save button. Each
 * change is sent at once; changes made while a save is running are combined
 * into one that follows it, so saves never overlap or land out of order. A
 * save carries on if its editor closes, so nothing typed is lost.
 */

const runningSaves = new Set<Promise<void>>();

/** `onresult` gets what went wrong when a save fails, and null when one works. */
export function createSaver<Value>(
  save: (value: Value) => Promise<unknown>,
  onresult: (problem: unknown) => void,
): (value: Value) => void {
  let waiting: { value: Value } | null = null;
  let isSaving = false;

  async function saveUntilNoneWaiting() {
    while (waiting) {
      const { value } = waiting;
      waiting = null;
      try {
        await save(value);
        onresult(null);
      } catch (problem) {
        onresult(problem);
      }
    }
    isSaving = false;
  }

  return (value) => {
    waiting = { value };
    if (isSaving) return;
    isSaving = true;
    const thisRun = saveUntilNoneWaiting().finally(() => runningSaves.delete(thisRun));
    runningSaves.add(thisRun);
  };
}

/** Wait for this before loading anything a saver writes, or the load can miss the last edit. */
export async function savesFinished() {
  while (runningSaves.size > 0) await Promise.all(runningSaves);
}
