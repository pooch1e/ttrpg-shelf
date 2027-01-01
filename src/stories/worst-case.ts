/**
 * worst-case — the most awkward data someone could plausibly type, shaped like
 * the fixtures: long and unbreakable names, one-letter names, blanks, other
 * scripts and extreme numbers. Each new screen has a "Worst case" story.
 */
import type { Campaign, Note, Session } from "#lib/api.ts";

const LONG_NAME = "Aleksandra Wiśniewska-Kowalczyk, Keeper of the Ninety-Nine Lanterns";
const UNBREAKABLE = "https://example.com/campaigns/glass-waste/handouts/vault-door-v12-final.pdf";

export const campaigns: Campaign[] = [
  { id: 1, name: LONG_NAME, sessionCount: 1, noteCount: 1284 },
  { id: 2, name: "X", sessionCount: 0, noteCount: 0 },
];

export const sessions: Session[] = [
  { id: 2, campaignId: 1, number: 9999, date: "2026-09-30", title: "In which the party, against all advice, opens the vault" },
  { id: 1, campaignId: 1, number: 0, date: "2026-12-01", title: "" },
];

export const notes: Note[] = [
  { title: LONG_NAME, body: `${UNBREAKABLE}\n\nFound under the floor.`, sessionId: 2 },
  { title: UNBREAKABLE, body: "", sessionId: 1 },
  { title: "J", body: "ตลาดน้ำใต้ดิน · Đường hầm phía bắc · 🐉🔥", sessionId: null },
  { title: "", body: "", sessionId: 2 },
].map((note, index) => ({ id: index + 1, campaignId: 1, updatedAt: 0, ...note }));
