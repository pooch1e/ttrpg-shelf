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
import { forgetCampaign } from "#lib/assistant/forget.ts";
import { campaigns as campaignStore } from "#lib/campaigns.svelte.ts";
import { mockAssistant, type AssistantData } from "./assistant-backend";
import * as fixtures from "./fixtures";

interface Data extends AssistantData {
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
  for (const { id } of campaigns) forgetCampaign(id);
  Object.assign(campaignStore, { list: [], loaded: false, chosenId: null });

  const commands: Record<string, (args: any) => unknown> = {
    ...mockAssistant(data),
    list_campaigns: () => campaigns,
    create_campaign: ({ name }: { name: string }) => {
      campaigns = [...campaigns, { id: ++nextId, name, sessionCount: 0, noteCount: 0, characterCount: 0 }];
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
      sessions = [{ id: ++nextId, campaignId, hasRecapMaterial: false, ...details }, ...sessions];
      return nextId;
    },
    update_session: ({ id, details }: { id: number; details: SessionDetails }) => {
      sessions = sessions.map((session) => (session.id === id ? { ...session, ...details } : session));
    },
    delete_session: ({ id }: Session) => {
      sessions = sessions.filter((session) => session.id !== id);
      notes = notes.map((note) => (note.sessionId === id ? { ...note, sessionId: null } : note));
    },
    list_notes: ({ query: { campaign, session, character, text = "" } }: { query: NoteQuery }) =>
      notes.filter(
        (note) =>
          note.campaignId === campaign &&
          (session == null || note.sessionId === session) &&
          (character == null || note.characterId === character) &&
          `${note.title}\n${note.body}`.toLowerCase().includes(text.trim().toLowerCase()),
      ),
    create_note: ({ campaignId, sessionId, characterId }: Note) => {
      const empty = { title: "", body: "", updatedAt: Date.now() / 1000, isPrivate: false, recapFor: null };
      const note: Note = { id: ++nextId, campaignId, sessionId, characterId, ...empty };
      notes = [note, ...notes];
      return note;
    },
    update_note: ({ id, title, body }: Note) => {
      notes = notes.map((note) => (note.id === id ? { ...note, title, body } : note));
    },
    move_note: ({ id, sessionId, characterId }: Note) => {
      notes = notes.map((note) => (note.id === id ? { ...note, sessionId, characterId } : note));
    },
    set_note_private: ({ id, isPrivate }: Note) => {
      notes = notes.map((note) => (note.id === id ? { ...note, isPrivate } : note));
    },
    delete_note: ({ id }: Note) => {
      notes = notes.filter((note) => note.id !== id);
    },
    list_characters: ({ campaignId }: Character) => characters.filter((character) => character.campaignId === campaignId),
    create_character: ({ campaignId, details }: { campaignId: number; details: CharacterDetails }) => {
      characters = [...characters, { id: ++nextId, campaignId, ...details }];
      return nextId;
    },
    update_character: ({ id, details }: { id: number; details: CharacterDetails }) => {
      characters = characters.map((character) => (character.id === id ? { ...character, ...details } : character));
    },
    delete_character: ({ id }: Character) => {
      characters = characters.filter((character) => character.id !== id);
      notes = notes.map((note) => (note.characterId === id ? { ...note, characterId: null } : note));
    },
    get_encounter: () => encounter,
    save_encounter: (args: { encounter: Encounter }) => {
      encounter = args.encounter;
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
