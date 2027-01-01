/**
 * worst-case — the most awkward data someone could plausibly type, shaped like
 * the fixtures: long and unbreakable names, one-letter names, blanks, other
 * scripts and extreme numbers. Each new screen has a "Worst case" story.
 */
import type { Campaign, Character, Encounter, Note, Session } from "#lib/api.ts";

const LONG_NAME = "Aleksandra Wiśniewska-Kowalczyk, Keeper of the Ninety-Nine Lanterns";
const UNBREAKABLE = "https://example.com/campaigns/glass-waste/handouts/vault-door-v12-final.pdf";

export const campaigns: Campaign[] = [
  { id: 1, name: LONG_NAME, sessionCount: 1, noteCount: 1284, characterCount: 1 },
  { id: 2, name: "X", sessionCount: 0, noteCount: 0, characterCount: 0 },
];

export const sessions: Session[] = [
  { id: 2, campaignId: 1, number: 9999, date: "2026-09-30", title: "In which the party, against all advice, opens the vault", hasRecapMaterial: true },
  { id: 1, campaignId: 1, number: 0, date: "2026-12-01", title: "", hasRecapMaterial: false },
];

export const notes: Note[] = [
  { title: LONG_NAME, body: `${UNBREAKABLE}\n\nFound under the floor.`, sessionId: 2, characterId: 1 },
  { title: UNBREAKABLE, body: "", sessionId: 1, characterId: null },
  { title: "J", body: "ตลาดน้ำใต้ดิน · Đường hầm phía bắc · 🐉🔥", sessionId: null, characterId: null },
  { title: "", body: "", sessionId: 2, characterId: null },
].map((note, index) => ({ id: index + 1, campaignId: 1, updatedAt: 0, isPrivate: index === 0, recapFor: null, ...note }));

export const characters: Character[] = [
  {
    id: 1,
    campaignId: 1,
    name: LONG_NAME,
    player: "bartholomew.fitzgerald@northwind-industries.example.com",
    stats: [
      { label: "Proficiency with improvised weapons", value: "Expert, except underwater" },
      { label: "XP", value: "1284350" },
      { label: "", value: "" },
    ],
    sections: [
      { title: "Everything carried, worn, owed and promised", body: UNBREAKABLE },
      { title: "", body: "" },
    ],
  },
  { id: 2, campaignId: 1, name: "J", player: "", stats: [], sections: [] },
];

export const encounter: Encounter = {
  round: 128,
  turnId: 1,
  combatants: [
    { id: 1, name: LONG_NAME, score: 10_000, characterId: 1 },
    { id: 2, name: "J", score: 7, characterId: 2 },
    { id: 3, name: UNBREAKABLE, score: 7, characterId: null },
    { id: 4, name: "🐉", score: -10_000, characterId: null },
  ],
};
