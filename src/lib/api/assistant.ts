/**
 * Assistant API — keys for the providers, each campaign's brief and chat, and
 * each session's transcript and recap. A key only ever goes in: nothing here
 * can read one back.
 */
import { Channel, invoke } from "@tauri-apps/api/core";

export type ProviderId = "claude" | "deepseek";

/** Why the assistant couldn't do something. Commands below reject with one of these. */
export type AssistantFailure =
  | { kind: "noKey" | "keyRefused" | "noCredit" | "offline" | "busy" | "tooLong" | "declined" }
  | { kind: "keychain" | "shelf" | "other"; detail: string };

export const hasProviderKey = (provider: ProviderId) => invoke<boolean>("has_provider_key", { provider });
export const saveProviderKey = (provider: ProviderId, key: string) =>
  invoke<void>("save_provider_key", { provider, key });
export const removeProviderKey = (provider: ProviderId) => invoke<void>("remove_provider_key", { provider });
/** Asks the provider for a word or two, to see whether the key works and has credit. */
export const checkProviderKey = (provider: ProviderId, model: string) =>
  invoke<void>("check_provider_key", { provider, model });

/** Who should write a reply, and an ID for stopping it. */
export interface ReplyRequest {
  id: string;
  provider: ProviderId;
  model: string;
}

/** How a reply ended. */
export type Ending = "finished" | "stopped" | "cutShort" | "interrupted" | "declined";

/** What went with a question, by title, and what didn't fit. */
export interface Sources {
  hasBrief: boolean;
  characters: string[];
  recaps: string[];
  notes: string[];
  /** Notes and recaps. */
  leftOut: string[];
  /** How many earlier questions, with their replies. */
  earlierLeftOut: number;
}

/** One question and its reply. */
export interface Exchange {
  id: number;
  question: string;
  reply: string;
  ending: Ending;
  provider: ProviderId;
  sources: Sources;
}

export const getBrief = (campaignId: number) => invoke<string>("get_brief", { campaignId });
export const setBrief = (campaignId: number, brief: string) => invoke<void>("set_brief", { campaignId, brief });
/** A campaign's conversation, oldest first. */
export const getChat = (campaignId: number) => invoke<Exchange[]>("get_chat", { campaignId });
export const clearChat = (campaignId: number) => invoke<void>("clear_chat", { campaignId });

/** Null if it was stopped before any text arrived, and then nothing is saved. */
export const askAssistant = (
  campaignId: number,
  question: string,
  request: ReplyRequest,
  onText: (text: string) => void,
) => invoke<Exchange | null>("ask_assistant", { campaignId, question, request, onText: new Channel(onText) });

export const stopAssistant = (requestId: string) => invoke<void>("stop_assistant", { requestId });

export interface TranscriptSummary {
  fileName: string;
  wordCount: number;
  importedAt: number;
}

export interface RecapDraft {
  players: string;
  gm: string;
  ending: Ending;
}

/** Everything the Recap tab shows for a session. */
export interface SessionRecap {
  transcript: TranscriptSummary | null;
  draft: RecapDraft | null;
  /** Whether saving would replace a recap that's already a note. */
  hasRecap: boolean;
}

export const getRecap = (sessionId: number) => invoke<SessionRecap>("get_recap", { sessionId });
export const importTranscript = (sessionId: number, path: string) =>
  invoke<void>("import_transcript", { sessionId, path });
export const pasteTranscript = (sessionId: number, text: string) =>
  invoke<void>("paste_transcript", { sessionId, text });
export const deleteTranscript = (sessionId: number) => invoke<void>("delete_transcript", { sessionId });

/** False if it was stopped before any text arrived, and then any older draft stays. */
export const writeRecap = (
  { id: sessionId, campaignId }: { id: number; campaignId: number },
  request: ReplyRequest,
  onText: (text: string) => void,
) => invoke<boolean>("write_recap", { campaignId, sessionId, request, onText: new Channel(onText) });

export const saveRecapDraft = (sessionId: number, draft: RecapDraft) =>
  invoke<void>("save_recap_draft", { sessionId, draft });
export const deleteRecapDraft = (sessionId: number) => invoke<void>("delete_recap_draft", { sessionId });
/** Turns the draft into notes, in place of any recap saved before. */
export const saveRecap = (sessionId: number) => invoke<void>("save_recap", { sessionId });
