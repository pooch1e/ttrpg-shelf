/**
 * API errors — turns whatever a command failed with into text to show.
 */

/** Tauri rejects with the serialised `CommandError`, which is a bare string. */
export function errorMessage(failure: unknown): string {
  return typeof failure === "string" ? failure : failure instanceof Error ? failure.message : String(failure);
}
