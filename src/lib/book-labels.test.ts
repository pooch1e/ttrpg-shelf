/**
 * Tests for book-labels — how many of the selected books share each tag and
 * collection, and which collections are still worth offering.
 */
import { describe, expect, it } from "vitest";
import type { Book, Collection } from "./api";
import { collectionsToOffer, countCollections, countTags } from "./book-labels";

const HORROR = { id: 1, name: "Horror" };
const ALIENS = { id: 2, name: "aliens" };

const bookWith = (labels: Partial<Pick<Book, "tags" | "collectionIds">>): Book => ({
  id: "book",
  path: "/books/book.pdf",
  title: "Book",
  size: 1,
  addedAt: 0,
  lastOpenedAt: null,
  lastPage: null,
  missing: false,
  tags: [],
  collectionIds: [],
  ...labels,
});

const collection = (id: number, name: string): Collection => ({ id, name, parentId: null, bookCount: 0 });

describe("countTags", () => {
  it("counts the books with each tag, by name whatever the capitals", () => {
    const books = [bookWith({ tags: [HORROR] }), bookWith({ tags: [HORROR, ALIENS] }), bookWith({})];
    expect(countTags(books)).toEqual([
      { id: 2, name: "aliens", count: 1 },
      { id: 1, name: "Horror", count: 2 },
    ]);
  });
});

describe("collections", () => {
  const collections = [collection(1, "Zines"), collection(2, "Modules"), collection(3, "Maps")];
  const paths = new Map([
    [1, "Library / Zines"],
    [2, "Library / Modules"],
    [3, "Library / Maps"],
  ]);
  const books = [bookWith({ collectionIds: [1, 2] }), bookWith({ collectionIds: [1] })];

  it("are counted by path", () => {
    expect(countCollections(books, paths)).toEqual([
      { id: 2, path: "Library / Modules", count: 1 },
      { id: 1, path: "Library / Zines", count: 2 },
    ]);
  });

  it("show a question mark when the path isn't known yet", () => {
    expect(countCollections([bookWith({ collectionIds: [9] })], paths)).toEqual([{ id: 9, path: "?", count: 1 }]);
  });

  it("are offered unless every book is already in them", () => {
    expect(collectionsToOffer(books, collections, paths)).toEqual([
      { id: 3, path: "Library / Maps" },
      { id: 2, path: "Library / Modules" },
    ]);
  });

  it("are offered by name when the path isn't known yet", () => {
    expect(collectionsToOffer([bookWith({})], [collection(9, "New")], paths)).toEqual([{ id: 9, path: "New" }]);
  });
});
