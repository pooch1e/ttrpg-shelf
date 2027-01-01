/**
 * focus — keeps the keyboard in place when the focused control disappears,
 * such as a form that closes or a row that's deleted. Without this, focus
 * falls back to the page and Escape stops closing the sheet.
 */
import { tick } from "svelte";

/** Focuses the first control in `container`, unless something else already has focus. */
export async function restoreFocus(container: HTMLElement | undefined) {
  await tick();
  if (document.activeElement && document.activeElement !== document.body) return;
  container?.querySelector<HTMLElement>("input, select, textarea, button")?.focus();
}
