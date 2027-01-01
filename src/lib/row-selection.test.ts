/**
 * Tests for row-selection — clicks with and without ⌘, Ctrl and Shift, the
 * checkboxes, and rows that go away. Rows are named after letters.
 */
import { describe, expect, it } from "vitest";
import { createRowSelection } from "./row-selection.svelte";

const ROWS = ["A", "B", "C", "D"];
const PLAIN = { shiftKey: false, metaKey: false, ctrlKey: false };
const SHIFT = { ...PLAIN, shiftKey: true };
const COMMAND = { ...PLAIN, metaKey: true };
const CONTROL = { ...PLAIN, ctrlKey: true };

const selected = (selection: ReturnType<typeof createRowSelection>) => [...selection.ids].sort().join("");

describe("clicking", () => {
  it("selects one row, and clicking it again clears it", () => {
    const selection = createRowSelection();
    selection.click(ROWS, 0, PLAIN);
    selection.click(ROWS, 2, PLAIN);
    expect(selected(selection)).toBe("C");
    selection.click(ROWS, 2, PLAIN);
    expect(selected(selection)).toBe("");
  });

  it("on one of several selected rows leaves just that one", () => {
    const selection = createRowSelection();
    selection.toggleAll(ROWS);
    selection.click(ROWS, 1, PLAIN);
    expect(selected(selection)).toBe("B");
  });

  it.each([
    ["⌘", COMMAND],
    ["Ctrl", CONTROL],
  ])("with %s adds and removes rows", (_key, keys) => {
    const selection = createRowSelection();
    selection.click(ROWS, 0, PLAIN);
    selection.click(ROWS, 3, keys);
    expect(selected(selection)).toBe("AD");
    selection.click(ROWS, 0, keys);
    expect(selected(selection)).toBe("D");
  });

  it("with Shift selects from the last row clicked, in either direction", () => {
    const selection = createRowSelection();
    selection.click(ROWS, 2, PLAIN);
    selection.click(ROWS, 3, SHIFT);
    expect(selected(selection)).toBe("CD");
    selection.click(ROWS, 0, SHIFT);
    expect(selected(selection)).toBe("ABC");
  });

  it("with Shift starts from the last checkbox used", () => {
    const selection = createRowSelection();
    selection.toggle(ROWS, 1);
    selection.click(ROWS, 3, SHIFT);
    expect(selected(selection)).toBe("BCD");
  });

  it("with Shift selects one row when nothing was clicked before", () => {
    const selection = createRowSelection();
    selection.click(ROWS, 2, SHIFT);
    expect(selected(selection)).toBe("C");
  });
});

describe("selecting everything", () => {
  it("completes a part selection, then clears it", () => {
    const selection = createRowSelection();
    selection.toggle(ROWS, 1);
    selection.toggleAll(ROWS);
    expect(selected(selection)).toBe("ABCD");
    selection.toggleAll(ROWS);
    expect(selected(selection)).toBe("");
  });
});

it("drops rows that are no longer listed", () => {
  const selection = createRowSelection();
  selection.toggleAll(ROWS);
  selection.keepOnly(["B", "D", "E"]);
  expect(selected(selection)).toBe("BD");
});
