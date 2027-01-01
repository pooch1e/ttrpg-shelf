/**
 * confirm-delete — asks before something is deleted for good, in the system's
 * own dialog.
 */
import { confirm } from "@tauri-apps/plugin-dialog";

/** `kind` names what's being deleted, such as "note". `question` says what goes with it. */
export function confirmDelete(kind: string, question: string): Promise<boolean> {
  return confirm(question, { title: `Delete ${kind}`, kind: "warning", okLabel: "Delete" });
}
