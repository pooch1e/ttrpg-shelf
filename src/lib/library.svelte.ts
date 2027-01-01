/**
 * library — everything the library page shows, kept in step with the database:
 * it reloads after every change, and scans the folders for new books.
 */
import { confirm, open } from "@tauri-apps/plugin-dialog";
import {
  addRoot,
  errorMessage,
  listBooks,
  listCollections,
  listRoots,
  listTags,
  rescan,
  type Book,
  type Collection,
  type Root,
  type Tag,
} from "#lib/api.ts";
import type { Confirmation } from "#lib/library-confirmations.ts";
import { createLibraryFilters } from "#lib/library-filters.svelte.ts";
import { createRowSelection } from "#lib/row-selection.svelte.ts";
import { describeChanges } from "#lib/scan-report.ts";

interface LibraryData {
  roots: Root[];
  /** The books that match the filters. */
  books: Book[];
  tags: Tag[];
  collections: Collection[];
  /** Every present book, whatever the filters. */
  totalBooks: number;
  missingCount: number;
}

export type Library = ReturnType<typeof createLibrary>;

let hasScannedThisSession = false;

export function createLibrary() {
  const filters = createLibraryFilters();
  const selection = createRowSelection();

  let data = $state.raw<LibraryData>({
    roots: [],
    books: [],
    tags: [],
    collections: [],
    totalBooks: 0,
    missingCount: 0,
  });
  let isScanning = $state(false);
  let unreachableRoots = $state.raw<string[]>([]);
  let toast = $state<string | null>(null);
  let error = $state<string | null>(null);
  let latestRefresh = 0;

  async function refresh() {
    // Responses can arrive out of order while typing; only the newest wins.
    const thisRefresh = ++latestRefresh;
    try {
      const [roots, books, tags, collections, presentBooks, missingBooks] = await Promise.all([
        listRoots(),
        listBooks(filters.query),
        listTags(),
        listCollections(),
        listBooks({}),
        listBooks({ missing: true }),
      ]);
      if (thisRefresh !== latestRefresh) return;
      const missingCount = missingBooks.length;
      data = { roots, books, tags, collections, totalBooks: presentBooks.length, missingCount };
      if (filters.dropStale(data)) void refresh();
      selection.keepOnly(books.map((book) => book.id));
    } catch (failure) {
      error = errorMessage(failure);
    }
  }

  /** Runs a change, reports any failure, and reloads the library either way. */
  async function change(action: () => Promise<unknown>) {
    error = null;
    try {
      await action();
    } catch (failure) {
      error = errorMessage(failure);
    }
    await refresh();
  }

  /** Asks before a destructive change; a dialog that fails to open counts as "no". */
  async function changeIfConfirmed({ title, question, okLabel }: Confirmation, action: () => Promise<unknown>) {
    try {
      if (!(await confirm(question, { title, kind: "warning", okLabel }))) return;
    } catch (failure) {
      error = errorMessage(failure);
      return;
    }
    await change(action);
  }

  /** Scans every folder. A scan nobody asked for stays quiet unless it found something. */
  async function scan({ isQuiet = false } = {}) {
    isScanning = true;
    error = null;
    try {
      const report = await rescan();
      unreachableRoots = report.unreachableRoots;
      const changes = describeChanges(report);
      if (changes || !isQuiet) toast = changes || "Up to date";
    } catch (failure) {
      error = errorMessage(failure);
    } finally {
      isScanning = false;
    }
    await refresh();
  }

  async function addFolders() {
    const picked = await open({ directory: true, multiple: true, title: "Add library folders" });
    if (!picked) return;
    try {
      for (const path of Array.isArray(picked) ? picked : [picked]) await addRoot(path);
    } catch (failure) {
      error = errorMessage(failure);
      return;
    }
    await scan();
  }

  /** Loads the library, and looks for new books the first time it's opened. */
  async function start() {
    await refresh();
    if (hasScannedThisSession || data.roots.length === 0) return;
    hasScannedThisSession = true;
    await scan({ isQuiet: true });
  }

  return {
    filters,
    selection,
    get roots() {
      return data.roots;
    },
    get books() {
      return data.books;
    },
    get tags() {
      return data.tags;
    },
    get collections() {
      return data.collections;
    },
    get totalBooks() {
      return data.totalBooks;
    },
    get missingCount() {
      return data.missingCount;
    },
    get isScanning() {
      return isScanning;
    },
    get unreachableRoots() {
      return unreachableRoots;
    },
    get toast() {
      return toast;
    },
    get error() {
      return error;
    },
    hideToast: () => (toast = null),
    refresh,
    change,
    changeIfConfirmed,
    scan,
    addFolders,
    start,
  };
}
