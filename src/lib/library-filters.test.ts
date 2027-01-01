/**
 * Tests for library-filters — what's asked of the database for each filter,
 * the remembered sort, and filters whose tag or collection has gone.
 */
import { beforeEach, describe, expect, it, vi } from "vitest";
import { createLibraryFilters } from "./library-filters.svelte";

const SORT_STORAGE_KEY = "shelf.sort";

let storage: Map<string, string>;

beforeEach(() => {
  storage = new Map();
  vi.stubGlobal("localStorage", {
    getItem: (key: string) => storage.get(key) ?? null,
    setItem: (key: string, value: string) => void storage.set(key, value),
  });
});

const ZINES = { id: 7, name: "Zines", parentId: null, bookCount: 0 };
const HORROR = { id: 1, name: "horror", bookCount: 1 };
const everything = { tags: [HORROR], collections: [ZINES], missingCount: 1 };

describe("query", () => {
  it("asks for every present book by title to begin with", () => {
    expect(createLibraryFilters().query).toEqual({
      sort: "title",
      text: undefined,
      tags: [],
      tagMode: "all",
      collection: null,
      missing: false,
    });
  });

  it("carries every filter", () => {
    const filters = createLibraryFilters();
    filters.view = { kind: "collection", id: 7 };
    filters.text = "  core ";
    filters.toggleTag(1);
    filters.toggleTag(2);
    filters.tagMode = "any";
    filters.sort = "size";
    expect(filters.query).toEqual({
      sort: "size",
      text: "core",
      tags: [1, 2],
      tagMode: "any",
      collection: 7,
      missing: false,
    });
  });

  it("asks for missing books in their view", () => {
    const filters = createLibraryFilters();
    filters.view = { kind: "missing" };
    expect(filters.query).toMatchObject({ collection: null, missing: true });
  });
});

describe("tags and text", () => {
  it("count as filtering until they're cleared", () => {
    const filters = createLibraryFilters();
    filters.text = "   ";
    expect(filters.isFiltering).toBe(false);
    filters.toggleTag(1);
    expect(filters.isFiltering).toBe(true);
    filters.toggleTag(1);
    expect(filters.isFiltering).toBe(false);
    filters.text = "core";
    filters.toggleTag(1);
    filters.clear();
    expect([filters.isFiltering, filters.text, filters.selectedTags]).toEqual([false, "", []]);
  });
});

describe("sort", () => {
  it("is remembered", () => {
    createLibraryFilters().sort = "lastOpened";
    expect(storage.get(SORT_STORAGE_KEY)).toBe("lastOpened");
    expect(createLibraryFilters().sort).toBe("lastOpened");
  });

  it("falls back to title when the saved one is damaged or unreachable", () => {
    storage.set(SORT_STORAGE_KEY, "nonsense");
    expect(createLibraryFilters().sort).toBe("title");
    vi.stubGlobal("localStorage", undefined);
    const filters = createLibraryFilters();
    filters.sort = "size";
    expect(filters.sort).toBe("size");
  });
});

describe("dropStale", () => {
  it("changes nothing while everything still exists", () => {
    const filters = createLibraryFilters();
    filters.toggleTag(1);
    filters.view = { kind: "collection", id: 7 };
    expect(filters.dropStale(everything)).toBe(false);
    filters.view = { kind: "missing" };
    expect(filters.dropStale(everything)).toBe(false);
    expect([filters.view, filters.selectedTags]).toEqual([{ kind: "missing" }, [1]]);
  });

  it("lets go of a deleted tag and keeps the others", () => {
    const filters = createLibraryFilters();
    filters.toggleTag(1);
    filters.toggleTag(2);
    expect(filters.dropStale(everything)).toBe(true);
    expect(filters.selectedTags).toEqual([1]);
  });

  it("leaves a deleted collection, and the missing view once nothing is missing", () => {
    const filters = createLibraryFilters();
    filters.view = { kind: "collection", id: 8 };
    expect(filters.dropStale(everything)).toBe(true);
    expect(filters.view).toEqual({ kind: "all" });
    filters.view = { kind: "missing" };
    expect(filters.dropStale({ ...everything, missingCount: 0 })).toBe(true);
    expect(filters.view).toEqual({ kind: "all" });
  });
});
