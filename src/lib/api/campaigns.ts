/**
 * Campaign API — campaigns, their sessions and their notes.
 */
import { invoke } from "@tauri-apps/api/core";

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
  /** A transcript or an unsaved recap, which would go if this were deleted. */
  hasRecapMaterial: boolean;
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
  /** Never sent to the assistant. */
  isPrivate: boolean;
  /** Who a saved recap is for, or null for any other note. */
  recapFor: "players" | "gm" | null;
}

/** What a note is about, besides its campaign. */
export type NoteLinks = Pick<Note, "sessionId" | "characterId">;

export interface NoteQuery {
  campaign: number;
  session?: number | null;
  character?: number;
  text?: string;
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
export const setNotePrivate = (id: number, isPrivate: boolean) =>
  invoke<void>("set_note_private", { id, isPrivate });
export const deleteNote = (id: number) => invoke<void>("delete_note", { id });
