/**
 * backend — stands in for the Rust commands in stories of components that load
 * their own data. It keeps changes in memory until the story is reloaded, and
 * answers yes to every confirmation.
 */
import { mockIPC } from "@tauri-apps/api/mocks";
import type { Campaign, Note, NoteQuery, Session, SessionDetails } from "#lib/api.ts";
import { campaigns as store } from "#lib/campaigns.svelte.ts";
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
  Object.assign(store, { list: [], loaded: false, chosenId: null });

  const commands: Record<string, (args: any) => unknown> = {
    list_campaigns: () => campaigns,
    create_campaign: ({ name }: { name: string }) => {
      campaigns = [...campaigns, { id: ++nextId, name, sessionCount: 0, noteCount: 0 }];
      return nextId;
    },
    rename_campaign: ({ id, name }: Campaign) => {
      campaigns = campaigns.map((c) => (c.id === id ? { ...c, name } : c));
    },
    delete_campaign: ({ id }: Campaign) => {
      campaigns = campaigns.filter((c) => c.id !== id);
    },
    list_sessions: ({ campaignId }: Session) => sessions.filter((s) => s.campaignId === campaignId),
    create_session: ({ campaignId, details }: { campaignId: number; details: SessionDetails }) => {
      sessions = [{ id: ++nextId, campaignId, ...details }, ...sessions];
      return nextId;
    },
    update_session: ({ id, details }: { id: number; details: SessionDetails }) => {
      sessions = sessions.map((s) => (s.id === id ? { ...s, ...details } : s));
    },
    delete_session: ({ id }: Session) => {
      sessions = sessions.filter((s) => s.id !== id);
      notes = notes.map((n) => (n.sessionId === id ? { ...n, sessionId: null } : n));
    },
    list_notes: ({ query: { campaign, session, text = "" } }: { query: NoteQuery }) =>
      notes.filter(
        (n) =>
          n.campaignId === campaign &&
          (session == null || n.sessionId === session) &&
          `${n.title}\n${n.body}`.toLowerCase().includes(text.trim().toLowerCase()),
      ),
    create_note: ({ campaignId, sessionId }: Note) => {
      const note = { id: ++nextId, campaignId, sessionId, title: "", body: "", updatedAt: Date.now() / 1000 };
      notes = [note, ...notes];
      return note;
    },
    update_note: ({ id, title, body }: Note) => {
      notes = notes.map((n) => (n.id === id ? { ...n, title, body } : n));
    },
    move_note: ({ id, sessionId }: Note) => {
      notes = notes.map((n) => (n.id === id ? { ...n, sessionId } : n));
    },
    delete_note: ({ id }: Note) => {
      notes = notes.filter((n) => n.id !== id);
    },
    "plugin:dialog|message": ({ buttons }: { buttons: { OkCancelCustom?: [string, string] } }) =>
      buttons.OkCancelCustom?.[0] ?? "Ok",
  };

  mockIPC((command, args) => {
    const run = commands[command];
    if (!run) throw new Error(`No stand-in for ${command}`);
    return run(args) ?? null;
  });
}
