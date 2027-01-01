/**
 * backend — stands in for the Rust commands in stories of components that load
 * their own data. It keeps changes in memory until the story is reloaded, and
 * answers yes to every confirmation.
 */
import { mockIPC } from "@tauri-apps/api/mocks";
import type {
  Campaign,
  Character,
  CharacterDetails,
  Encounter,
  Note,
  NoteQuery,
  Session,
  SessionDetails,
} from "#lib/api.ts";
import { campaigns as store } from "#lib/campaigns.svelte.ts";
import * as fixtures from "./fixtures";

interface Data {
  campaigns?: Campaign[];
  sessions?: Session[];
  notes?: Note[];
  characters?: Character[];
  encounter?: Encounter;
}

/** Call from a story's beforeEach. Leave out a list to use the fixtures. */
export function mockBackend(data: Data = {}) {
  let { campaigns, sessions, notes, characters, encounter } = structuredClone({ ...fixtures, ...data });
  let nextId = 100;
  Object.assign(store, { list: [], loaded: false, chosenId: null });

  const commands: Record<string, (args: any) => unknown> = {
    list_campaigns: () => campaigns,
    create_campaign: ({ name }: { name: string }) => {
      campaigns = [...campaigns, { id: ++nextId, name, sessionCount: 0, noteCount: 0, characterCount: 0 }];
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
    list_notes: ({ query: { campaign, session, character, text = "" } }: { query: NoteQuery }) =>
      notes.filter(
        (n) =>
          n.campaignId === campaign &&
          (session == null || n.sessionId === session) &&
          (character == null || n.characterId === character) &&
          `${n.title}\n${n.body}`.toLowerCase().includes(text.trim().toLowerCase()),
      ),
    create_note: ({ campaignId, sessionId, characterId }: Note) => {
      const note = { id: ++nextId, campaignId, sessionId, characterId, title: "", body: "", updatedAt: Date.now() / 1000 };
      notes = [note, ...notes];
      return note;
    },
    update_note: ({ id, title, body }: Note) => {
      notes = notes.map((n) => (n.id === id ? { ...n, title, body } : n));
    },
    move_note: ({ id, sessionId, characterId }: Note) => {
      notes = notes.map((n) => (n.id === id ? { ...n, sessionId, characterId } : n));
    },
    delete_note: ({ id }: Note) => {
      notes = notes.filter((n) => n.id !== id);
    },
    list_characters: ({ campaignId }: Character) => characters.filter((c) => c.campaignId === campaignId),
    create_character: ({ campaignId, details }: { campaignId: number; details: CharacterDetails }) => {
      characters = [...characters, { id: ++nextId, campaignId, ...details }];
      return nextId;
    },
    update_character: ({ id, details }: { id: number; details: CharacterDetails }) => {
      characters = characters.map((c) => (c.id === id ? { ...c, ...details } : c));
    },
    delete_character: ({ id }: Character) => {
      characters = characters.filter((c) => c.id !== id);
      notes = notes.map((n) => (n.characterId === id ? { ...n, characterId: null } : n));
    },
    get_encounter: () => encounter,
    save_encounter: (args: { encounter: Encounter }) => {
      encounter = args.encounter;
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
