/**
 * Tests for library-edits — changes to several books apply to the ones that
 * were selected when asked, even if the selection changes before the answer.
 */
import { beforeEach, expect, it, vi } from "vitest";
import { createLibraryEdits } from "./library-edits";
import { createRowSelection } from "./row-selection.svelte";

const api = vi.hoisted(() => ({ forgetBook: vi.fn(), tagBooks: vi.fn() }));
vi.mock("#lib/api.ts", () => api);

beforeEach(() => void vi.resetAllMocks());

/** A library that answers yes to every question, but only once `answer` is called. */
function libraryWithSelection(...ids: string[]) {
  const selection = createRowSelection();
  selection.toggleAll(ids);
  let answer = () => {};
  const changeIfConfirmed = vi.fn(async (_confirmation: unknown, action: () => Promise<unknown>) => {
    await new Promise<void>((resolve) => (answer = resolve));
    await action();
  });
  const change = async (action: () => Promise<unknown>) => void (await action());
  return { selection, edits: createLibraryEdits({ selection, change, changeIfConfirmed }), changeIfConfirmed, answer: () => answer() };
}

it("tags every selected book", async () => {
  const { edits } = libraryWithSelection("A", "B");
  await edits.tagSelected("horror");
  expect(api.tagBooks).toHaveBeenCalledWith(["A", "B"], "horror");
});

it("forgets the books it asked about", async () => {
  const { edits, selection, changeIfConfirmed, answer } = libraryWithSelection("A", "B");
  const forgetting = edits.forgetSelected();
  expect(changeIfConfirmed.mock.calls[0][0]).toMatchObject({ title: "Forget missing books" });
  selection.click(["C"], 0, { shiftKey: false, metaKey: false, ctrlKey: false });
  answer();
  await forgetting;
  expect(api.forgetBook.mock.calls.map(([id]) => id)).toEqual(["A", "B"]);
});
