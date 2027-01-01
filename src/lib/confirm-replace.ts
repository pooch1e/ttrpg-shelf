/**
 * confirm-replace — asks before new text takes the place of old, in the
 * system's own dialog.
 */
import { confirm } from "@tauri-apps/plugin-dialog";

/** `kind` names what's being replaced, such as "recap". */
export function confirmReplace(kind: string, question: string): Promise<boolean> {
  return confirm(question, { title: `Replace ${kind}`, kind: "warning", okLabel: "Replace" });
}
