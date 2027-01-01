/**
 * library-confirmations — what's asked before something in the library is
 * deleted, with what will and won't be lost.
 */
import type { Tag } from "./api";
import type { CollectionNode } from "./collections";

export interface Confirmation {
  title: string;
  question: string;
  okLabel: string;
}

export function confirmDeleteCollection({ name, children }: CollectionNode): Confirmation {
  const nested = children.length > 0 ? " Its subcollections will move up a level." : "";
  return {
    title: "Delete collection",
    question: `Delete the collection “${name}”? Books stay in your library.${nested}`,
    okLabel: "Delete",
  };
}

export function confirmDeleteTag({ name, bookCount }: Tag): Confirmation {
  return {
    title: "Delete tag",
    question: `Delete the tag “${name}” from ${bookCount} book(s)?`,
    okLabel: "Delete",
  };
}

export function confirmForgetBooks(count: number): Confirmation {
  const books = count === 1 ? "this book" : `${count} books`;
  return {
    title: "Forget missing books",
    question: `Forget ${books}? Tags, collections and reading progress will be deleted.`,
    okLabel: "Forget",
  };
}
