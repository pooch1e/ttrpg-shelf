/**
 * backend — stands in for the Rust commands in stories of components that load
 * their own data. It keeps changes in memory until the story is reloaded, and
 * answers yes to every confirmation.
 */
import { mockIPC } from "@tauri-apps/api/mocks";
import type { Campaign, Note, NoteQuery, Session, SessionDetails } from "#lib/api.ts";
import { campaigns as campaignStore } from "#lib/campaigns.svelte.ts";
import * as fixtures from "./fixtures";

interface Data {
  campaigns?: Campaign[];
  sessions?: Session[];
  notes?: Note[];
}

/** Call from a story's beforeEach. Leave out a list to use the fixtures. */
export function mockBackend(data: Data = {}) {
  let { campaigns, sessions, notes } = structuredClone({ ...fixtures, ...data });
  let nextId = 100;
  Object.assign(campaignStore, { list: [], loaded: false, chosenId: null });

  const commands: Record<string, (args: any) => unknown> = {
    list_campaigns: () => campaigns,
    create_campaign: ({ name }: { name: string }) => {
      campaigns = [...campaigns, { id: ++nextId, name, sessionCount: 0, noteCount: 0 }];
      return nextId;
    },
    rename_campaign: ({ id, name }: Campaign) => {
      campaigns = campaigns.map((campaign) => (campaign.id === id ? { ...campaign, name } : campaign));
    },
    delete_campaign: ({ id }: Campaign) => {
      campaigns = campaigns.filter((campaign) => campaign.id !== id);
    },
    list_sessions: ({ campaignId }: Session) => sessions.filter((session) => session.campaignId === campaignId),
    create_session: ({ campaignId, details }: { campaignId: number; details: SessionDetails }) => {
      sessions = [{ id: ++nextId, campaignId, ...details }, ...sessions];
      return nextId;
    },
    update_session: ({ id, details }: { id: number; details: SessionDetails }) => {
      sessions = sessions.map((session) => (session.id === id ? { ...session, ...details } : session));
    },
    delete_session: ({ id }: Session) => {
      sessions = sessions.filter((session) => session.id !== id);
      notes = notes.map((note) => (note.sessionId === id ? { ...note, sessionId: null } : note));
    },
    list_notes: ({ query: { campaign, session, text = "" } }: { query: NoteQuery }) =>
      notes.filter(
        (note) =>
          note.campaignId === campaign &&
          (session == null || note.sessionId === session) &&
          `${note.title}\n${note.body}`.toLowerCase().includes(text.trim().toLowerCase()),
      ),
    create_note: ({ campaignId, sessionId }: Note) => {
      const note = { id: ++nextId, campaignId, sessionId, title: "", body: "", updatedAt: Date.now() / 1000 };
      notes = [note, ...notes];
      return note;
    },
    update_note: ({ id, title, body }: Note) => {
      notes = notes.map((note) => (note.id === id ? { ...note, title, body } : note));
    },
    move_note: ({ id, sessionId }: Note) => {
      notes = notes.map((note) => (note.id === id ? { ...note, sessionId } : note));
    },
    delete_note: ({ id }: Note) => {
      notes = notes.filter((note) => note.id !== id);
    },
    "plugin:dialog|message": ({ buttons }: { buttons: { OkCancelCustom?: [string, string] } }) =>
      buttons.OkCancelCustom?.[0] ?? "Ok",
  };

  mockIPC((command, args) => {
    const answer = commands[command];
    if (!answer) throw new Error(`No stand-in for ${command}`);
    return answer(args) ?? null;
  });
}
