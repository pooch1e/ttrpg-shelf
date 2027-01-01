/**
 * assistant-backend — stands in for the assistant's commands in stories. No
 * story reaches a real provider.
 */
import type { AssistantFailure, Exchange, ProviderId, RecapDraft, SessionRecap } from "#lib/api.ts";

export interface AssistantData {
  /** Providers with a key saved. */
  keys?: ProviderId[];
  /** Makes everything that would reach a provider fail this way. */
  failure?: AssistantFailure;
  brief?: string;
  exchanges?: Exchange[];
  recap?: SessionRecap;
  /** What a reply starts with before waiting for Stop. Without it, replies finish at once. */
  unfinishedReply?: string;
}

interface ReplyArguments {
  question: string;
  request: { id: string; provider: ProviderId };
  onText: { onmessage: (text: string) => void };
}

const NO_SOURCES = { hasBrief: false, characters: [], recaps: [], notes: [], leftOut: [], earlierLeftOut: 0 };
const NO_RECAP: SessionRecap = { transcript: null, draft: null, hasRecap: false };

export function mockAssistant({
  keys = ["claude"],
  failure,
  brief = "",
  exchanges = [],
  recap = NO_RECAP,
  unfinishedReply,
}: AssistantData): Record<string, (args: any) => unknown> {
  const providersWithKeys = new Set(keys);
  const stops = new Map<string, () => void>();
  let savedExchanges = exchanges;
  let savedRecap = recap;

  const keepTranscript = (fileName: string, wordCount: number) => {
    savedRecap = { ...savedRecap, transcript: { fileName, wordCount, importedAt: 0 } };
  };

  /** Gives the reply's text, and waits for Stop if there's an unfinished one. */
  async function reply({ request, onText }: ReplyArguments, text: string): Promise<string> {
    if (failure) throw failure;
    onText.onmessage(unfinishedReply ?? text);
    if (unfinishedReply === undefined) return text;
    await new Promise<void>((resolve) => stops.set(request.id, resolve));
    return unfinishedReply;
  }

  return {
    has_provider_key: ({ provider }: { provider: ProviderId }) => providersWithKeys.has(provider),
    save_provider_key: ({ provider }: { provider: ProviderId }) => void providersWithKeys.add(provider),
    remove_provider_key: ({ provider }: { provider: ProviderId }) => void providersWithKeys.delete(provider),
    check_provider_key: () => {
      if (failure) throw failure;
    },
    get_brief: () => brief,
    set_brief: (args: { brief: string }) => {
      brief = args.brief;
    },
    get_chat: () => savedExchanges,
    clear_chat: () => {
      savedExchanges = [];
    },
    ask_assistant: async (args: ReplyArguments): Promise<Exchange> => {
      const text = await reply(args, "Rust flakes drift in the red light.");
      const ending = unfinishedReply === undefined ? "finished" : "stopped";
      const { question, request } = args;
      const id = savedExchanges.length + 1000;
      const exchange: Exchange = { id, question, reply: text, ending, provider: request.provider, sources: NO_SOURCES };
      savedExchanges = [...savedExchanges, exchange];
      return exchange;
    },
    stop_assistant: ({ requestId }: { requestId: string }) => stops.get(requestId)?.(),
    get_recap: () => savedRecap,
    "plugin:dialog|open": () => "/transcripts/session-3.md",
    import_transcript: () => keepTranscript("session-3.md", 31_400),
    paste_transcript: ({ text }: { text: string }) => keepTranscript("Pasted text", text.split(/\s+/).length),
    delete_transcript: () => {
      savedRecap = { ...savedRecap, transcript: null };
    },
    write_recap: async (args: ReplyArguments) => {
      const draft: RecapDraft = { players: await reply(args, "Previously…"), gm: "- Loose ends", ending: "finished" };
      savedRecap = { ...savedRecap, draft };
      return true;
    },
    save_recap_draft: ({ draft }: { draft: RecapDraft }) => {
      savedRecap = { ...savedRecap, draft };
    },
    save_recap: () => {
      savedRecap = { ...savedRecap, draft: null, hasRecap: true };
    },
  };
}
