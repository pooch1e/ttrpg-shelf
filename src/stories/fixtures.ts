/**
 * fixtures — invented books, tags and collections for stories, shaped like the
 * data the Rust backend returns.
 */
import type { Book, Collection, Tag } from "#lib/api.ts";

const DAY = 86_400;
const START = Date.UTC(2026, 10, 3) / 1000;

export const tags: Tag[] = ["adventure", "bestiary", "core rules", "horror", "one-shot"].map((name, i) => ({
  id: i + 1,
  name,
  bookCount: [3, 1, 2, 3, 2][i],
}));

export const collections: Collection[] = [
  { id: 1, parentId: null, name: "Nine Lanterns", bookCount: 1 },
  { id: 2, parentId: 1, name: "Adventures", bookCount: 3 },
  { id: 3, parentId: 1, name: "Supplements", bookCount: 2 },
  { id: 4, parentId: null, name: "Hollow Star", bookCount: 1 },
  { id: 5, parentId: 4, name: "Ships and stations", bookCount: 1 },
  { id: 6, parentId: null, name: "One evening", bookCount: 1 },
];

const rows: [title: string, megabytes: number, page: number | null, tagIds: number[], collectionId: number][] = [
  ["Ashfall Bestiary", 212, 41, [2], 3],
  ["Caravans of the Glass Waste", 96, 12, [1], 2],
  ["The Drowned Archive", 73, 30, [1, 4], 2],
  ["Hollow Star Crew Manual", 148, 88, [3, 4], 4],
  ["Nine Lanterns Core Rules", 341, 164, [3], 1],
  ["A Quiet Keep", 18, null, [5], 6],
  ["Saltmarrow Gazetteer", 187, 7, [], 3],
  ["Station Nemea", 54, 23, [4, 5], 5],
  ["Wardens of the Low Moon", 129, null, [1], 2],
];

export const books: Book[] = rows.map(([title, megabytes, lastPage, tagIds, collectionId], i) => ({
  id: `book-${i + 1}`,
  path: `/Users/gm/Drive/TTRPG/${title}.pdf`,
  title,
  size: megabytes * 1024 * 1024,
  addedAt: START + i * DAY,
  lastOpenedAt: lastPage === null ? null : START + (40 + i) * DAY,
  lastPage,
  missing: false,
  tags: tags.filter((t) => tagIds.includes(t.id)).map(({ id, name }) => ({ id, name })),
  collectionIds: [collectionId],
}));

export const missingBook: Book = {
  ...books[6],
  id: "book-missing",
  title: "Lantern Roads (draft)",
  path: "/Users/gm/Drive/TTRPG/Lantern Roads (draft).pdf",
  lastPage: null,
  missing: true,
};
