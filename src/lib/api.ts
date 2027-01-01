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

export interface Campaign {
  id: number;
  name: string;
  sessionCount: number;
  noteCount: number;
  characterCount: number;
}

/** The parts of a session people fill in. */
export interface SessionDetails {
  number: number;
  /** The day it was played, as YYYY-MM-DD. */
  date: string;
  /** Empty when the session has no title. */
  title: string;
}

export interface Session extends SessionDetails {
  id: number;
  campaignId: number;
}

export interface Note {
  id: number;
  campaignId: number;
  /** Null for both means the note belongs to the campaign as a whole. */
  sessionId: number | null;
  characterId: number | null;
  title: string;
  body: string;
  updatedAt: number;
}

/** What a note is about, besides its campaign. */
export type NoteLinks = Pick<Note, "sessionId" | "characterId">;

export interface NoteQuery {
  campaign: number;
  session?: number | null;
  character?: number;
  text?: string;
}

/** A short labelled value, such as "STR" and "14". */
export interface Stat {
  label: string;
  value: string;
}

/** A titled block of text, such as an inventory. */
export interface Section {
  title: string;
  body: string;
}

/** The parts of a character people fill in. */
export interface CharacterDetails {
  name: string;
  player: string;
  stats: Stat[];
  sections: Section[];
}

export interface Character extends CharacterDetails {
  id: number;
  campaignId: number;
}

export interface Combatant {
  /** Unique within the encounter. */
  id: number;
  name: string;
  score: number | null;
  /** Null for quick entries such as monsters. */
  characterId: number | null;
}

export interface Encounter {
  /** 0 until the encounter starts. */
  round: number;
  /** Whose turn it is, by combatant id. */
  turnId: number | null;
  /** In turn order. */
  combatants: Combatant[];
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

export const listCampaigns = () => invoke<Campaign[]>("list_campaigns");
export const createCampaign = (name: string) => invoke<number>("create_campaign", { name });
export const renameCampaign = (id: number, name: string) => invoke<void>("rename_campaign", { id, name });
export const deleteCampaign = (id: number) => invoke<void>("delete_campaign", { id });

export const listSessions = (campaignId: number) => invoke<Session[]>("list_sessions", { campaignId });
export const createSession = (campaignId: number, details: SessionDetails) =>
  invoke<number>("create_session", { campaignId, details });
export const updateSession = (id: number, details: SessionDetails) =>
  invoke<void>("update_session", { id, details });
export const deleteSession = (id: number) => invoke<void>("delete_session", { id });

export const listNotes = (query: NoteQuery) => invoke<Note[]>("list_notes", { query });
export const createNote = (campaignId: number, links: NoteLinks) =>
  invoke<Note>("create_note", { campaignId, ...links });
export const updateNote = (id: number, title: string, body: string) =>
  invoke<void>("update_note", { id, title, body });
export const moveNote = (id: number, links: NoteLinks) => invoke<void>("move_note", { id, ...links });
export const deleteNote = (id: number) => invoke<void>("delete_note", { id });

export const listCharacters = (campaignId: number) => invoke<Character[]>("list_characters", { campaignId });
export const createCharacter = (campaignId: number, details: CharacterDetails) =>
  invoke<number>("create_character", { campaignId, details });
export const updateCharacter = (id: number, details: CharacterDetails) =>
  invoke<void>("update_character", { id, details });
export const deleteCharacter = (id: number) => invoke<void>("delete_character", { id });

export const getEncounter = (campaignId: number) => invoke<Encounter>("get_encounter", { campaignId });
export const saveEncounter = (campaignId: number, encounter: Encounter) =>
  invoke<void>("save_encounter", { campaignId, encounter });

/** Tauri rejects with the serialised `CommandError`, which is a bare string. */
export function errorMessage(err: unknown): string {
  return typeof err === "string" ? err : err instanceof Error ? err.message : String(err);
}
