/**
 * book-labels — which tags and collections the selected books have, and how
 * many of those books share each one.
 */
import type { Book, Collection } from "./api";

export interface TagCount {
  id: number;
  name: string;
  count: number;
}

export interface CollectionChoice {
  id: number;
  /** Where the collection sits, such as "Library / Mothership". */
  path: string;
}

export interface CollectionCount extends CollectionChoice {
  count: number;
}

const byPath = (first: CollectionChoice, second: CollectionChoice) => first.path.localeCompare(second.path);

export function countTags(books: Book[]): TagCount[] {
  const counts = new Map<number, TagCount>();
  for (const { id, name } of books.flatMap((book) => book.tags)) {
    counts.set(id, { id, name, count: (counts.get(id)?.count ?? 0) + 1 });
  }
  return [...counts.values()].sort((first, second) => first.name.localeCompare(second.name));
}

export function countCollections(books: Book[], paths: Map<number, string>): CollectionCount[] {
  const counts = new Map<number, number>();
  for (const id of books.flatMap((book) => book.collectionIds)) counts.set(id, (counts.get(id) ?? 0) + 1);
  return [...counts].map(([id, count]) => ({ id, count, path: paths.get(id) ?? "?" })).sort(byPath);
}

/** The collections at least one of the books could still be added to. */
export function collectionsToOffer(
  books: Book[],
  collections: Collection[],
  paths: Map<number, string>,
): CollectionChoice[] {
  return collections
    .filter(({ id }) => !books.every((book) => book.collectionIds.includes(id)))
    .map(({ id, name }) => ({ id, path: paths.get(id) ?? name }))
    .sort(byPath);
}
