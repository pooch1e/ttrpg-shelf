/**
 * Tests for library — answers that arrive out of order, what's shown when
 * something fails, and what a scan says. The database and the system's dialogs
 * are stood in for.
 */
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { Book, BookQuery } from "./api";

const api = vi.hoisted(() => ({
  addRoot: vi.fn(),
  listBooks: vi.fn(),
  listCollections: vi.fn(),
  listRoots: vi.fn(),
  listTags: vi.fn(),
  rescan: vi.fn(),
  errorMessage: (failure: unknown) => String(failure),
}));
const dialog = vi.hoisted(() => ({ confirm: vi.fn(), open: vi.fn() }));
vi.mock("#lib/api.ts", () => api);
vi.mock("@tauri-apps/plugin-dialog", () => dialog);

const NOTHING_FOUND = { added: 0, updated: 0, missing: 0, failed: 0, unreachableRoots: [] };
const CONFIRMATION = { title: "Delete tag", question: "Delete it?", okLabel: "Delete" };

const bookCalled = (id: string) => ({ id }) as Book;
const idsOf = (books: Book[]) => books.map((book) => book.id).join("");

/** A fresh copy each time, because the scan at launch happens once per session. */
async function newLibrary() {
  vi.resetModules();
  const { createLibrary } = await import("./library.svelte.ts");
  return createLibrary();
}

beforeEach(() => {
  vi.resetAllMocks();
  vi.stubGlobal("localStorage", undefined);
  api.listRoots.mockResolvedValue([{ id: 1, path: "/books" }]);
  api.listTags.mockResolvedValue([]);
  api.listCollections.mockResolvedValue([]);
  api.listBooks.mockImplementation(async (query: BookQuery) => (query.missing ? [] : [bookCalled("A"), bookCalled("B")]));
  api.rescan.mockResolvedValue(NOTHING_FOUND);
});

describe("refresh", () => {
  it("loads the books and their totals", async () => {
    api.listBooks.mockImplementation(async (query: BookQuery) => {
      if (query.missing) return [bookCalled("C")];
      return query.text ? [bookCalled("A")] : [bookCalled("A"), bookCalled("B")];
    });
    const library = await newLibrary();
    library.filters.text = "a";
    await library.refresh();
    expect([idsOf(library.books), library.totalBooks, library.missingCount]).toEqual(["A", 2, 1]);
  });

  it("ignores an older answer that arrives late", async () => {
    const library = await newLibrary();
    let answerFirst = (_books: Book[]) => {};
    api.listBooks.mockImplementationOnce(() => new Promise((resolve) => (answerFirst = resolve)));
    const firstRefresh = library.refresh();
    await library.refresh();
    answerFirst([bookCalled("old")]);
    await firstRefresh;
    expect(idsOf(library.books)).toBe("AB");
  });

  it("forgets selected books that are no longer listed", async () => {
    const library = await newLibrary();
    library.selection.toggleAll(["A", "Z"]);
    await library.refresh();
    expect([...library.selection.ids]).toEqual(["A"]);
  });

  it("asks again when a filter has to be dropped", async () => {
    const library = await newLibrary();
    library.filters.view = { kind: "collection", id: 8 };
    await library.refresh();
    await vi.waitFor(() => expect(api.listBooks).toHaveBeenCalledTimes(6));
    expect(api.listBooks.mock.calls[3][0].collection).toBe(null);
  });
});

describe("change", () => {
  it("reloads, and clears the last error", async () => {
    const library = await newLibrary();
    await library.change(() => Promise.reject("name taken"));
    expect([library.error, idsOf(library.books)]).toEqual(["name taken", "AB"]);
    await library.change(async () => {});
    expect(library.error).toBe(null);
  });

  it("waits for a yes when it can't be undone", async () => {
    const library = await newLibrary();
    const deleteTag = vi.fn().mockResolvedValue(undefined);
    dialog.confirm.mockResolvedValueOnce(false);
    await library.changeIfConfirmed(CONFIRMATION, deleteTag);
    expect(deleteTag).not.toHaveBeenCalled();
    dialog.confirm.mockResolvedValueOnce(true);
    await library.changeIfConfirmed(CONFIRMATION, deleteTag);
    expect(deleteTag).toHaveBeenCalledOnce();
    expect(dialog.confirm).toHaveBeenLastCalledWith("Delete it?", { title: "Delete tag", kind: "warning", okLabel: "Delete" });
  });

  it("counts a dialog that won't open as a no", async () => {
    const library = await newLibrary();
    const deleteTag = vi.fn();
    dialog.confirm.mockRejectedValueOnce("no dialog");
    await library.changeIfConfirmed(CONFIRMATION, deleteTag);
    expect(deleteTag).not.toHaveBeenCalled();
    expect(library.error).toBe("no dialog");
  });
});

describe("scan", () => {
  it("says what changed, or that nothing did", async () => {
    const library = await newLibrary();
    api.rescan.mockResolvedValueOnce({ ...NOTHING_FOUND, added: 2, unreachableRoots: ["/usb"] });
    await library.scan();
    expect([library.toast, library.unreachableRoots, library.isScanning]).toEqual(["2 added", ["/usb"], false]);
    await library.scan();
    expect([library.toast, library.unreachableRoots]).toEqual(["Up to date", []]);
  });

  it("stops and explains when it fails", async () => {
    const library = await newLibrary();
    api.rescan.mockRejectedValueOnce("disk gone");
    await library.scan();
    expect([library.error, library.isScanning, library.toast]).toEqual(["disk gone", false, null]);
  });

  it("runs once at launch, and stays quiet unless it finds something", async () => {
    const library = await newLibrary();
    await library.start();
    await library.start();
    expect(api.rescan).toHaveBeenCalledOnce();
    expect(library.toast).toBe(null);
  });

  it("doesn't run at launch without folders", async () => {
    api.listRoots.mockResolvedValue([]);
    const library = await newLibrary();
    await library.start();
    expect(api.rescan).not.toHaveBeenCalled();
  });
});

describe("addFolders", () => {
  it("adds each one and scans", async () => {
    const library = await newLibrary();
    dialog.open.mockResolvedValueOnce(["/a", "/b"]);
    await library.addFolders();
    expect(api.addRoot.mock.calls).toEqual([["/a"], ["/b"]]);
    expect(api.rescan).toHaveBeenCalledOnce();
  });

  it("does nothing when nobody picks one", async () => {
    const library = await newLibrary();
    dialog.open.mockResolvedValueOnce(null);
    await library.addFolders();
    expect(api.rescan).not.toHaveBeenCalled();
  });

  it("explains a folder that can't be added, without scanning", async () => {
    const library = await newLibrary();
    dialog.open.mockResolvedValueOnce(["/a"]);
    api.addRoot.mockRejectedValueOnce("already added");
    await library.addFolders();
    expect(library.error).toBe("already added");
    expect(api.rescan).not.toHaveBeenCalled();
  });
});
