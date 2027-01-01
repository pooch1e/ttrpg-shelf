/** Tests for library-confirmations — each question says what will be lost. */
import { describe, expect, it } from "vitest";
import { confirmDeleteCollection, confirmDeleteTag, confirmForgetBooks } from "./library-confirmations";

const collection = { id: 1, name: "Zines", parentId: null, bookCount: 2, totalBooks: 2, children: [] };

describe("deleting a collection", () => {
  it("says the books stay", () => {
    expect(confirmDeleteCollection(collection)).toEqual({
      title: "Delete collection",
      question: "Delete the collection “Zines”? Books stay in your library.",
      okLabel: "Delete",
    });
  });

  it("says where the collections inside it go", () => {
    expect(confirmDeleteCollection({ ...collection, children: [collection] }).question).toBe(
      "Delete the collection “Zines”? Books stay in your library. Its subcollections will move up a level.",
    );
  });
});

it("says how many books lose a deleted tag", () => {
  expect(confirmDeleteTag({ id: 1, name: "horror", bookCount: 3 })).toEqual({
    title: "Delete tag",
    question: "Delete the tag “horror” from 3 book(s)?",
    okLabel: "Delete",
  });
});

it("says what's lost by forgetting books", () => {
  expect(confirmForgetBooks(1)).toEqual({
    title: "Forget missing books",
    question: "Forget this book? Tags, collections and reading progress will be deleted.",
    okLabel: "Forget",
  });
  expect(confirmForgetBooks(4).question).toBe(
    "Forget 4 books? Tags, collections and reading progress will be deleted.",
  );
});
