/** Tests for scan-report — the summary shown after looking for books. */
import { expect, it } from "vitest";
import { describeChanges } from "./scan-report";

const nothing = { added: 0, updated: 0, missing: 0, failed: 0, unreachableRoots: [] };

it("lists only what changed", () => {
  expect(describeChanges({ ...nothing, added: 12, failed: 1 })).toBe("12 added · 1 unreadable");
  expect(describeChanges({ ...nothing, updated: 2, missing: 3 })).toBe("2 updated · 3 missing");
});

it("is empty when nothing changed", () => {
  expect(describeChanges({ ...nothing, unreachableRoots: ["/books"] })).toBe("");
});
