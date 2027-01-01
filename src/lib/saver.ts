/**
 * saver — saves text as it's typed, with no delay and no Save button. Each
 * change is sent at once; changes made while a save is running are combined
 * into one that follows it, so saves never overlap or land out of order. A
 * save carries on if its editor closes, so nothing typed is lost.
 */

const running = new Set<Promise<void>>();

/** `onresult` gets the error when a save fails, and null when one works. */
export function createSaver<T>(
  save: (value: T) => Promise<unknown>,
  onresult: (error: unknown) => void,
): (value: T) => void {
  let waiting: { value: T } | null = null;
  let busy = false;

  async function drain() {
    while (waiting) {
      const { value } = waiting;
      waiting = null;
      try {
        await save(value);
        onresult(null);
      } catch (err) {
        onresult(err);
      }
    }
    busy = false;
  }

  return (value) => {
    waiting = { value };
    if (busy) return;
    busy = true;
    const run = drain().finally(() => running.delete(run));
    running.add(run);
  };
}

/** Wait for this before loading anything a saver writes, or the load can miss the last edit. */
export async function savesFinished() {
  while (running.size > 0) await Promise.all(running);
}
