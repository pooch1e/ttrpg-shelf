/**
 * chat — each campaign's conversation with the assistant. It lives here and not
 * in a component, so a reply carries on while the sheet is closed.
 */
import { askAssistant, clearChat, getChat, type Exchange } from "#lib/api.ts";
import { createKept } from "#lib/assistant/kept.ts";
import { chosenProvider } from "#lib/assistant/provider-choice.svelte.ts";
import { PROVIDERS } from "#lib/assistant/providers.ts";
import { createReply } from "#lib/assistant/reply.svelte.ts";
import { savesFinished } from "#lib/saver.ts";

function createChat(campaignId: number) {
  let exchanges = $state.raw<Exchange[]>([]);
  let isLoaded = $state(false);
  let question = $state("");
  let askedQuestion = $state("");
  const reply = createReply();
  /** Replies saved since a load began, which the load may have missed. */
  const addMissing = (loaded: Exchange[]) => {
    const loadedIds = new Set(loaded.map(({ id }) => id));
    return [...loaded, ...exchanges.filter(({ id }) => !loadedIds.has(id))];
  };

  return {
    /** Oldest first, without the one being written. */
    get exchanges() {
      return exchanges;
    },
    get isLoaded() {
      return isLoaded;
    },
    /** What's typed but not sent yet. */
    get question() {
      return question;
    },
    set question(text: string) {
      question = text;
    },
    /** The question being answered now. */
    get askedQuestion() {
      return askedQuestion;
    },
    reply,
    /** The name of the provider that wrote the last reply, if another is chosen now. */
    get previousProviderName(): string | null {
      const previous = exchanges.at(-1)?.provider;
      if (previous === undefined || previous === chosenProvider().id) return null;
      return PROVIDERS[previous].name;
    },
    async load() {
      exchanges = addMissing(await getChat(campaignId));
      isLoaded = true;
    },
    /** Sends what's typed. If that fails or is stopped at once, it's put back. */
    async send() {
      const asked = question.trim();
      if (asked === "" || reply.isWriting) return;
      askedQuestion = asked;
      question = "";
      const exchange = await reply.run(async (request, onText) => {
        // The brief or a note may have just been edited, and the answer should use it.
        await savesFinished();
        return askAssistant(campaignId, asked, request, onText);
      });
      if (exchange) exchanges = [...exchanges, exchange];
      else question = [asked, question].filter(Boolean).join("\n\n");
    },
    async clear() {
      await clearChat(campaignId);
      exchanges = [];
    },
  };
}

export type Chat = ReturnType<typeof createChat>;

const chats = createKept<Chat>();

/** The same chat each time, for as long as the app runs. */
export const chatFor = (campaignId: number): Chat => chats.get(campaignId, () => createChat(campaignId));

export const forgetChat = (campaignId: number) => chats.forget((id) => id === campaignId);
