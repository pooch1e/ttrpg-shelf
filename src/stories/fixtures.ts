/**
 * fixtures — invented books, tags, collections, campaigns, notes and characters
 * for stories, shaped like the data the Rust backend returns.
 */
import type { Book, Campaign, Character, Collection, Encounter, Note, Session, Tag } from "#lib/api.ts";

const DAY = 86_400;
const START = Date.UTC(2026, 10, 3) / 1000;

export const tags: Tag[] = ["adventure", "bestiary", "core rules", "horror", "one-shot"].map((name, i) => ({
  id: i + 1,
  name,
  bookCount: [3, 1, 2, 3, 2][i],
}));

export const collections: Collection[] = [
  { id: 1, parentId: null, name: "Nine Lanterns", bookCount: 1 },
  { id: 2, parentId: 1, name: "Adventures", bookCount: 3 },
  { id: 3, parentId: 1, name: "Supplements", bookCount: 2 },
  { id: 4, parentId: null, name: "Hollow Star", bookCount: 1 },
  { id: 5, parentId: 4, name: "Ships and stations", bookCount: 1 },
  { id: 6, parentId: null, name: "One evening", bookCount: 1 },
];

const rows: [title: string, megabytes: number, page: number | null, tagIds: number[], collectionId: number][] = [
  ["Ashfall Bestiary", 212, 41, [2], 3],
  ["Caravans of the Glass Waste", 96, 12, [1], 2],
  ["The Drowned Archive", 73, 30, [1, 4], 2],
  ["Hollow Star Crew Manual", 148, 88, [3, 4], 4],
  ["Nine Lanterns Core Rules", 341, 164, [3], 1],
  ["A Quiet Keep", 18, null, [5], 6],
  ["Saltmarrow Gazetteer", 187, 7, [], 3],
  ["Station Nemea", 54, 23, [4, 5], 5],
  ["Wardens of the Low Moon", 129, null, [1], 2],
];

export const books: Book[] = rows.map(([title, megabytes, lastPage, tagIds, collectionId], i) => ({
  id: `book-${i + 1}`,
  path: `/Users/gm/Drive/TTRPG/${title}.pdf`,
  title,
  size: megabytes * 1024 * 1024,
  addedAt: START + i * DAY,
  lastOpenedAt: lastPage === null ? null : START + (40 + i) * DAY,
  lastPage,
  missing: false,
  tags: tags.filter((t) => tagIds.includes(t.id)).map(({ id, name }) => ({ id, name })),
  collectionIds: [collectionId],
}));

export const missingBook: Book = {
  ...books[6],
  id: "book-missing",
  title: "Lantern Roads (draft)",
  path: "/Users/gm/Drive/TTRPG/Lantern Roads (draft).pdf",
  lastPage: null,
  missing: true,
};

export const campaigns: Campaign[] = [
  { id: 1, name: "The Glass Waste", sessionCount: 3, noteCount: 4, characterCount: 3 },
  { id: 2, name: "Tuesday one-shots", sessionCount: 0, noteCount: 0, characterCount: 0 },
];

export const sessions: Session[] = [
  { id: 3, campaignId: 1, number: 3, date: "2026-12-15", title: "The drowned archive", hasRecapMaterial: true },
  { id: 2, campaignId: 1, number: 2, date: "2026-12-08", title: "", hasRecapMaterial: false },
  { id: 1, campaignId: 1, number: 1, date: "2026-12-01", title: "Salt and lanterns", hasRecapMaterial: false },
];

export const notes: Note[] = [
  ["Vault door", "Three locks, one key. The **warden** knows where the other two went.", 3],
  ["Ilse the lamplighter", "Talks to her lantern. It answers.\n\n- Wants: oil from the low moon\n- Fears: the tide bell", 2],
  ["House rules", "- Torches last one hour at the table\n- Everyone gets one reroll a night", null],
  ["", "", 1],
].map(([title, body, sessionId], index) => ({
  id: index + 1,
  campaignId: 1,
  title: title as string,
  body: body as string,
  sessionId: sessionId as number | null,
  characterId: index === 1 ? 1 : null,
  updatedAt: START - index * DAY,
  isPrivate: index === 0,
  recapFor: null,
}));

const stats = (text: string) =>
  text.split(", ").map((pair) => {
    const [label, value] = pair.split(": ");
    return { label, value };
  });

/** One from a d20 fantasy game, one from a sci-fi horror game, and one barely started. */
export const characters: Character[] = [
  {
    id: 1,
    campaignId: 1,
    name: "Ilse Varga",
    player: "Priya",
    stats: stats("Class: Wizard 3, HP: 17, AC: 12, STR: 8, DEX: 14, CON: 13, INT: 17, WIS: 12, CHA: 10"),
    sections: [
      { title: "Inventory", body: "Spellbook, lantern that answers back, 14 gp" },
      { title: "Backstory", body: "Left the lamplighters' guild over a matter of oil." },
    ],
  },
  {
    id: 2,
    campaignId: 1,
    name: "Okafor",
    player: "Sam",
    stats: stats("Class: Marine, Combat: 45, Fear: 30, Stress: 3, Wounds: 1/2"),
    sections: [{ title: "Conditions", body: "Coward: must save to start violence" }],
  },
  { id: 3, campaignId: 1, name: "", player: "", stats: [], sections: [] },
];

export const encounter: Encounter = {
  round: 2,
  turnId: 3,
  combatants: [
    { id: 1, name: "Okafor", score: 19, characterId: 2 },
    { id: 3, name: "Glass wolf", score: 14, characterId: null },
    { id: 2, name: "Ilse Varga", score: 14, characterId: 1 },
    { id: 4, name: "The warden of the third lock", score: null, characterId: null },
  ],
};
