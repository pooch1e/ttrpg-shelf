/**
 * api — typed wrappers around the Tauri commands in `src-tauri/src/commands.rs`.
 * Field names mirror the Rust structs (serialised as camelCase).
 */
import { invoke } from "@tauri-apps/api/core";

export type SortKey = "title" | "dateAdded" | "lastOpened" | "size";

export interface Root {
  id: number;
  path: string;
}

export interface TagRef {
  id: number;
  name: string;
}

export interface Tag extends TagRef {
  bookCount: number;
}

export interface Collection {
  id: number;
  parentId: number | null;
  name: string;
  /** Present books directly in this collection, not counting subcollections. */
  bookCount: number;
}

export type TagMode = "all" | "any";

export interface BookQuery {
  sort?: SortKey;
  text?: string;
  tags?: number[];
  tagMode?: TagMode;
  collection?: number | null;
  /** List only missing books instead of only present ones. */
  missing?: boolean;
}

export interface Book {
  id: string;
  path: string;
  title: string;
  size: number;
  addedAt: number;
  lastOpenedAt: number | null;
  lastPage: number | null;
  missing: boolean;
  tags: TagRef[];
  collectionIds: number[];
}

export interface ScanReport {
  added: number;
  updated: number;
  missing: number;
  failed: number;
  unreachableRoots: string[];
}

export const listRoots = () => invoke<Root[]>("list_roots");
export const addRoot = (path: string) => invoke<Root>("add_root", { path });
export const removeRoot = (id: number) => invoke<void>("remove_root", { id });
export const rescan = () => invoke<ScanReport>("rescan");
export const listBooks = (query: BookQuery) => invoke<Book[]>("list_books", { query });
export const forgetBook = (id: string) => invoke<void>("forget_book", { id });

export const listTags = () => invoke<Tag[]>("list_tags");
export const tagBooks = (bookIds: string[], name: string) =>
  invoke<TagRef>("tag_books", { bookIds, name });
export const untagBooks = (bookIds: string[], tagId: number) =>
  invoke<void>("untag_books", { bookIds, tagId });
export const renameTag = (id: number, name: string) => invoke<void>("rename_tag", { id, name });
export const deleteTag = (id: number) => invoke<void>("delete_tag", { id });

export const listCollections = () => invoke<Collection[]>("list_collections");
export const createCollection = (name: string, parentId: number | null) =>
  invoke<Collection>("create_collection", { name, parentId });
export const renameCollection = (id: number, name: string) =>
  invoke<void>("rename_collection", { id, name });
export const moveCollection = (id: number, parentId: number | null) =>
  invoke<void>("move_collection", { id, parentId });
export const deleteCollection = (id: number) => invoke<void>("delete_collection", { id });
export const addToCollection = (bookIds: string[], collectionId: number) =>
  invoke<void>("add_to_collection", { bookIds, collectionId });
export const removeFromCollection = (bookIds: string[], collectionId: number) =>
  invoke<void>("remove_from_collection", { bookIds, collectionId });
export const openBook = (id: string) => invoke<Book>("open_book", { id });
export const setLastPage = (id: string, page: number) =>
  invoke<void>("set_last_page", { id, page });

export async function readBookRange(id: string, offset: number, length: number) {
  const buffer = await invoke<ArrayBuffer>("read_book_range", { id, offset, length });
  return new Uint8Array(buffer);
}

/** Tauri rejects with the serialised `CommandError`, which is a bare string. */
export function errorMessage(err: unknown): string {
  return typeof err === "string" ? err : err instanceof Error ? err.message : String(err);
}
