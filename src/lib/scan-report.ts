/**
 * scan-report — sums up in a few words what a scan of the folders changed.
 */
import type { ScanReport } from "./api";

/** Empty when nothing changed. */
export function describeChanges({ added, updated, missing, failed }: ScanReport): string {
  const changes = [];
  if (added) changes.push(`${added} added`);
  if (updated) changes.push(`${updated} updated`);
  if (missing) changes.push(`${missing} missing`);
  if (failed) changes.push(`${failed} unreadable`);
  return changes.join(" · ");
}
