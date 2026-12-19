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

export interface Book {
  id: string;
  path: string;
  title: string;
  size: number;
  addedAt: number;
  lastOpenedAt: number | null;
  lastPage: number | null;
  missing: boolean;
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
export const listBooks = (sort: SortKey) => invoke<Book[]>("list_books", { sort });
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
