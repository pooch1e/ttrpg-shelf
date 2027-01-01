/**
 * Tests for chat — a failed question isn't lost, a reply survives the sheet
 * closing, and a change of provider is noticed.
 */
import { beforeEach, describe, expect, it, vi } from "vitest";
import * as api from "#lib/api.ts";
import { createSaver } from "#lib/saver.ts";
import { chatFor } from "./chat.svelte";
import { chooseProvider } from "./provider-choice.svelte";

vi.mock("#lib/api.ts", async (importOriginal) => ({
  ...(await importOriginal<typeof api>()),
  getChat: vi.fn(async () => []),
  clearChat: vi.fn(async () => {}),
  askAssistant: vi.fn(),
}));

const exchange = (question: string, details: Partial<api.Exchange> = {}): api.Exchange => ({
  id: 1,
  question,
  reply: "A reply",
  ending: "finished",
  provider: "claude",
  sources: { hasBrief: false, characters: [], recaps: [], notes: [], leftOut: [], earlierLeftOut: 0 },
  ...details,
});

/** Chats are shared, so each test uses its own campaign. */
let campaignId = 0;

beforeEach(() => {
  vi.clearAllMocks();
  chooseProvider("claude");
  campaignId += 1;
});

describe("chatFor", () => {
  it("gives each campaign one chat of its own", () => {
    chatFor(campaignId).question = "Who is Mira?";
    expect(chatFor(campaignId).question).toBe("Who is Mira?");
    expect(chatFor(campaignId + 1000).question).toBe("");
  });

  it("loads what was said before", async () => {
    vi.mocked(api.getChat).mockResolvedValueOnce([exchange("Before")]);
    const chat = chatFor(campaignId);
    expect(chat.isLoaded).toBe(false);
    await chat.load();
    expect(chat.isLoaded).toBe(true);
    expect(api.getChat).toHaveBeenCalledExactlyOnceWith(campaignId);
    expect(chat.exchanges.map(({ question }) => question)).toEqual(["Before"]);
  });
});

describe("sending", () => {
  it("clears the box, and adds the reply when it's done", async () => {
    let finish = (_: api.Exchange) => {};
    vi.mocked(api.askAssistant).mockReturnValueOnce(new Promise((resolve) => (finish = resolve)));
    const chat = chatFor(campaignId);
    chat.question = "  Where is she? \n";
    const sending = chat.send();
    expect(chat.question).toBe("");
    expect(chat.askedQuestion).toBe("Where is she?");
    expect(chat.reply.isWriting).toBe(true);
    await vi.waitFor(() => expect(api.askAssistant).toHaveBeenCalled());
    expect(vi.mocked(api.askAssistant).mock.calls[0].slice(0, 2)).toEqual([campaignId, "Where is she?"]);
    finish(exchange("Where is she?"));
    await sending;
    expect(chat.exchanges).toEqual([exchange("Where is she?")]);
    expect(chat.reply.isWriting).toBe(false);
  });

  it("puts the question back after a failure", async () => {
    vi.mocked(api.askAssistant).mockRejectedValueOnce({ kind: "offline" });
    const chat = chatFor(campaignId);
    chat.question = "Where is she?";
    await chat.send();
    expect(chat.question).toBe("Where is she?");
    expect(chat.exchanges).toEqual([]);
    expect(chat.reply.problem?.remedy).toBe("retry");
  });

  it("puts the question back when it's stopped before any text", async () => {
    vi.mocked(api.askAssistant).mockResolvedValueOnce(null);
    const chat = chatFor(campaignId);
    chat.question = "Where is she?";
    await chat.send();
    expect(chat.question).toBe("Where is she?");
    expect(chat.reply.problem).toBeNull();
  });

  it("keeps anything typed in the meantime as well", async () => {
    let fail = (_: unknown) => {};
    vi.mocked(api.askAssistant).mockReturnValueOnce(new Promise((_, reject) => (fail = reject)));
    const chat = chatFor(campaignId);
    chat.question = "First";
    const sending = chat.send();
    chat.question = "Second";
    await vi.waitFor(() => expect(api.askAssistant).toHaveBeenCalled());
    fail({ kind: "offline" });
    await sending;
    expect(chat.question).toBe("First\n\nSecond");
  });

  it("waits for edits to the brief or a note to be saved, so they're sent too", async () => {
    vi.mocked(api.askAssistant).mockResolvedValueOnce(exchange("Where is she?"));
    let finishSaving = () => {};
    createSaver(() => new Promise<void>((resolve) => (finishSaving = resolve)), () => {})("edit");
    const chat = chatFor(campaignId);
    chat.question = "Where is she?";
    const sending = chat.send();
    await Promise.resolve();
    expect(api.askAssistant).not.toHaveBeenCalled();
    finishSaving();
    await sending;
    expect(api.askAssistant).toHaveBeenCalledOnce();
  });

  it("sends nothing while blank or still writing", async () => {
    const chat = chatFor(campaignId);
    chat.question = " \n";
    await chat.send();
    expect(api.askAssistant).not.toHaveBeenCalled();

    vi.mocked(api.askAssistant).mockReturnValueOnce(new Promise(() => {}));
    chat.question = "First";
    void chat.send();
    chat.question = "Second";
    await chat.send();
    await vi.waitFor(() => expect(api.askAssistant).toHaveBeenCalled());
    expect(api.askAssistant).toHaveBeenCalledOnce();
    expect(chat.question).toBe("Second");
    expect(chat.askedQuestion).toBe("First");
  });

  it("doesn't lose a reply that finishes while the chat is loading again", async () => {
    let finishLoading = (_: api.Exchange[]) => {};
    vi.mocked(api.getChat).mockReturnValueOnce(new Promise((resolve) => (finishLoading = resolve)));
    vi.mocked(api.askAssistant).mockResolvedValueOnce(exchange("New", { id: 2 }));
    const chat = chatFor(campaignId);
    const loading = chat.load();
    chat.question = "New";
    await chat.send();
    finishLoading([exchange("Old", { id: 1 })]);
    await loading;
    expect(chat.exchanges.map(({ question }) => question)).toEqual(["Old", "New"]);
  });
});

describe("New chat", () => {
  it("forgets the conversation and keeps what's typed", async () => {
    vi.mocked(api.getChat).mockResolvedValueOnce([exchange("Before")]);
    const chat = chatFor(campaignId);
    await chat.load();
    chat.question = "Next";
    await chat.clear();
    expect(api.clearChat).toHaveBeenCalledExactlyOnceWith(campaignId);
    expect(chat.exchanges).toEqual([]);
    expect(chat.question).toBe("Next");
  });
});

describe("previousProviderName", () => {
  it("is set only while the last reply came from another provider", async () => {
    vi.mocked(api.getChat).mockResolvedValueOnce([
      exchange("One", { provider: "deepseek" }),
      exchange("Two", { provider: "claude" }),
    ]);
    const chat = chatFor(campaignId);
    expect(chat.previousProviderName).toBeNull();
    await chat.load();
    expect(chat.previousProviderName).toBeNull();
    chooseProvider("deepseek");
    expect(chat.previousProviderName).toBe("Claude");
  });
});
