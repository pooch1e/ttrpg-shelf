/**
 * Character API — characters and the encounter they fight in.
 */
import { invoke } from "@tauri-apps/api/core";

/** A short labelled value, such as "STR" and "14". */
export interface Stat {
  label: string;
  value: string;
}

/** A titled block of text, such as an inventory. */
export interface Section {
  title: string;
  body: string;
}

/** The parts of a character people fill in. */
export interface CharacterDetails {
  name: string;
  player: string;
  stats: Stat[];
  sections: Section[];
}

export interface Character extends CharacterDetails {
  id: number;
  campaignId: number;
}

export interface Combatant {
  /** Unique within the encounter. */
  id: number;
  name: string;
  score: number | null;
  /** Null for quick entries such as monsters. */
  characterId: number | null;
}

export interface Encounter {
  /** 0 until the encounter starts. */
  round: number;
  /** Whose turn it is, by combatant id. */
  turnId: number | null;
  /** In turn order. */
  combatants: Combatant[];
}

export const listCharacters = (campaignId: number) => invoke<Character[]>("list_characters", { campaignId });
export const createCharacter = (campaignId: number, details: CharacterDetails) =>
  invoke<number>("create_character", { campaignId, details });
export const updateCharacter = (id: number, details: CharacterDetails) =>
  invoke<void>("update_character", { id, details });
export const deleteCharacter = (id: number) => invoke<void>("delete_character", { id });

export const getEncounter = (campaignId: number) => invoke<Encounter>("get_encounter", { campaignId });
export const saveEncounter = (campaignId: number, encounter: Encounter) =>
  invoke<void>("save_encounter", { campaignId, encounter });
