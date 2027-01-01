/**
 * recap — one session's transcript and the recap being written from it. Like a
 * chat, it lives here so that writing carries on while the sheet is closed.
 */
import {
  deleteRecapDraft,
  deleteTranscript,
  getRecap,
  importTranscript,
  pasteTranscript,
  saveRecap,
  writeRecap,
  type Session,
  type SessionRecap,
} from "#lib/api.ts";
import { createKept } from "#lib/assistant/kept.ts";
import { createReply } from "#lib/assistant/reply.svelte.ts";
import { savesFinished } from "#lib/saver.ts";

type RecapSession = Pick<Session, "id" | "campaignId">;

const EMPTY: SessionRecap = { transcript: null, draft: null, hasRecap: false };

function createRecap(session: RecapSession) {
  let contents = $state.raw<SessionRecap>(EMPTY);
  const reply = createReply();

  async function load() {
    await savesFinished();
    contents = await getRecap(session.id);
  }

  return {
    campaignId: session.campaignId,
    get transcript() {
      return contents.transcript;
    },
    get draft() {
      return contents.draft;
    },
    get hasRecap() {
      return contents.hasRecap;
    },
    reply,
    load,
    async importFile(path: string) {
      await importTranscript(session.id, path);
      await load();
    },
    async paste(text: string) {
      await pasteTranscript(session.id, text);
      await load();
    },
    async removeTranscript() {
      await deleteTranscript(session.id);
      await load();
    },
    /** Writes a draft in place of any other. */
    async write() {
      await reply.run(async (request, onText) => {
        // An edit to the old draft that's still being saved would replace the new one.
        await savesFinished();
        try {
          await writeRecap(session, request, onText);
        } finally {
          // Without a new draft, the old one comes back, and it may have been edited.
          await load();
        }
      });
    },
    async discardDraft() {
      await savesFinished();
      await deleteRecapDraft(session.id);
      await load();
    },
    /** Turns the draft into notes. */
    async save() {
      await savesFinished();
      await saveRecap(session.id);
      await load();
    },
  };
}

export type Recap = ReturnType<typeof createRecap>;

const recaps = createKept<Recap>();

/** The same recap each time, for as long as the app runs. */
export const recapFor = (session: RecapSession): Recap => recaps.get(session.id, () => createRecap(session));

export const forgetRecap = (sessionId: number) => recaps.forget((id) => id === sessionId);
export const forgetRecapsOf = (campaignId: number) => recaps.forget((_, recap) => recap.campaignId === campaignId);
