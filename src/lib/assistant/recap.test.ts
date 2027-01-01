/**
 * Tests for recap — what's shown always matches what's saved, and a new draft
 * never races an edit to the old one.
 */
import { beforeEach, describe, expect, it, vi } from "vitest";
import * as api from "#lib/api.ts";
import { createSaver } from "#lib/saver.ts";
import { recapFor } from "./recap.svelte";

vi.mock("#lib/api.ts", async (importOriginal) => ({
  ...(await importOriginal<typeof api>()),
  getRecap: vi.fn(),
  importTranscript: vi.fn(async () => {}),
  pasteTranscript: vi.fn(async () => {}),
  deleteTranscript: vi.fn(async () => {}),
  writeRecap: vi.fn(async () => true),
  deleteRecapDraft: vi.fn(async () => {}),
  saveRecap: vi.fn(async () => {}),
}));

const EMPTY: api.SessionRecap = { transcript: null, draft: null, hasRecap: false };
const transcript = { fileName: "session-3.md", wordCount: 31_400, importedAt: 1 };
const draft: api.RecapDraft = { players: "Previously…", gm: "- Loose ends", ending: "finished" };

/** Recaps are shared, so each test uses its own session. */
let session = { id: 0, campaignId: 7 };

beforeEach(() => {
  vi.clearAllMocks();
  vi.mocked(api.getRecap).mockResolvedValue(EMPTY);
  session = { ...session, id: session.id + 1 };
});

describe("recapFor", () => {
  it("gives each session one of its own", () => {
    expect(recapFor(session)).toBe(recapFor({ ...session }));
    expect(recapFor(session)).not.toBe(recapFor({ ...session, id: session.id + 1000 }));
  });

  it("loads what's saved", async () => {
    vi.mocked(api.getRecap).mockResolvedValueOnce({ transcript, draft, hasRecap: true });
    const recap = recapFor(session);
    expect(recap.isLoaded).toBe(false);
    await recap.load();
    expect(recap.isLoaded).toBe(true);
    expect(api.getRecap).toHaveBeenCalledExactlyOnceWith(session.id);
    expect(recap).toMatchObject({ transcript, draft, hasRecap: true });
  });

  it("shows an edit made just before it loads", async () => {
    let finishSaving = () => {};
    createSaver(() => new Promise<void>((resolve) => (finishSaving = resolve)), () => {})("edit");
    const loading = recapFor(session).load();
    await Promise.resolve();
    expect(api.getRecap).not.toHaveBeenCalled();
    finishSaving();
    await loading;
    expect(api.getRecap).toHaveBeenCalledOnce();
  });
});

describe("the transcript", () => {
  it("is shown once it's imported, pasted or deleted", async () => {
    const recap = recapFor(session);
    vi.mocked(api.getRecap).mockResolvedValueOnce({ ...EMPTY, transcript });
    await recap.importFile("/transcripts/session-3.md");
    expect(api.importTranscript).toHaveBeenCalledExactlyOnceWith(session.id, "/transcripts/session-3.md");
    expect(recap.transcript).toEqual(transcript);

    await recap.removeTranscript();
    expect(api.deleteTranscript).toHaveBeenCalledExactlyOnceWith(session.id);
    expect(recap.transcript).toBeNull();

    vi.mocked(api.getRecap).mockResolvedValueOnce({ ...EMPTY, transcript });
    await recap.paste("Hello");
    expect(api.pasteTranscript).toHaveBeenCalledExactlyOnceWith(session.id, "Hello");
    expect(recap.transcript).toEqual(transcript);
  });
});

describe("writing", () => {
  it("shows the draft when it's done", async () => {
    vi.mocked(api.getRecap).mockResolvedValueOnce({ ...EMPTY, transcript, draft });
    const recap = recapFor(session);
    await recap.write();
    expect(vi.mocked(api.writeRecap).mock.calls[0][0]).toMatchObject(session);
    expect(recap.draft).toEqual(draft);
  });

  it("waits for an edit to the old draft, which would replace the new one", async () => {
    let finishSaving = () => {};
    createSaver(() => new Promise<void>((resolve) => (finishSaving = resolve)), () => {})("edit");
    const recap = recapFor(session);
    const writing = recap.write();
    await Promise.resolve();
    expect(recap.reply.isWriting).toBe(true);
    expect(api.writeRecap).not.toHaveBeenCalled();
    finishSaving();
    await writing;
    expect(api.writeRecap).toHaveBeenCalledOnce();
  });

  it("keeps the old draft when it fails", async () => {
    vi.mocked(api.getRecap).mockResolvedValue({ ...EMPTY, transcript, draft });
    vi.mocked(api.writeRecap).mockRejectedValueOnce({ kind: "tooLong" });
    const recap = recapFor(session);
    await recap.write();
    expect(recap.reply.problem).not.toBeNull();
    expect(recap.draft).toEqual(draft);
  });
});

describe("the draft", () => {
  it("is gone once it's saved as notes", async () => {
    vi.mocked(api.getRecap).mockResolvedValueOnce({ ...EMPTY, transcript, draft });
    const recap = recapFor(session);
    await recap.load();
    vi.mocked(api.getRecap).mockResolvedValueOnce({ ...EMPTY, transcript, hasRecap: true });
    await recap.save();
    expect(api.saveRecap).toHaveBeenCalledExactlyOnceWith(session.id);
    expect(recap).toMatchObject({ draft: null, hasRecap: true });
  });

  it("can be thrown away", async () => {
    vi.mocked(api.getRecap).mockResolvedValueOnce({ ...EMPTY, draft });
    const recap = recapFor(session);
    await recap.load();
    await recap.discardDraft();
    expect(api.deleteRecapDraft).toHaveBeenCalledExactlyOnceWith(session.id);
    expect(recap.draft).toBeNull();
  });
});
