/**
 * conversations — invented chats and recaps for the assistant's stories, both
 * ordinary and as awkward as they could plausibly be.
 */
import type { Exchange, RecapDraft, Sources, TranscriptSummary } from "#lib/api.ts";

const sources: Sources = {
  hasBrief: true,
  characters: ["Ilse Varga", "Okafor", "Unnamed character"],
  recaps: ["Session 1 recap for players", "Session 1 recap for the GM"],
  notes: ["Ilse the lamplighter", "House rules"],
  leftOut: [],
  earlierLeftOut: 0,
};

export const exchanges: Exchange[] = [
  {
    id: 1,
    question: "Describe this place: the stairwell above the drowned archive",
    reply:
      "The steps are worn into shallow bowls, and every bowl holds water. It trembles when nobody is walking.\n\nSalt has crept up the walls to about knee height. Above that line the murals are bright as the day they were painted. Below it, somebody has scratched tally marks, in fives, and stopped at four.",
    ending: "finished",
    provider: "claude",
    sources,
  },
  {
    id: 2,
    question: "What do my notes say about Ilse's lantern?",
    reply: "It answers when she talks to it, and she wants oil from the low moon for it. Your notes don't say",
    ending: "stopped",
    provider: "claude",
    sources,
  },
];

export const transcript: TranscriptSummary = { fileName: "session-3.md", wordCount: 31_400, importedAt: 0 };

export const draft: RecapDraft = {
  players:
    "Previously, you followed the lamplighters' tunnel until it met the tide. Ilse's lantern went quiet for the first time, and Okafor held a door that didn't want to be held.",
  gm: "- The warden knows where the other two keys went, and lied about it\n- Okafor owes the ferryman a favour\n- Nobody asked about the bell",
  ending: "finished",
};

const LONG_TITLE = "https://example.com/campaigns/glass-waste/handouts/vault-door-v12-final.pdf";

export const worstExchanges: Exchange[] = [
  {
    id: 1,
    question: `${LONG_TITLE}\n\nAleksandra Wiśniewska-Kowalczyk? ตลาดน้ำใต้ดิน · Đường hầm phía bắc · 🐉🔥`,
    reply: `<b>Not bold</b> **nor this** ${LONG_TITLE}\n\n${"It goes on, and on, and then on again. ".repeat(40)}`,
    ending: "cutShort",
    provider: "deepseek",
    sources: {
      ...sources,
      characters: [LONG_TITLE, "J"],
      notes: Array.from({ length: 140 }, (_, index) => `Note ${index + 1}`),
      leftOut: [LONG_TITLE, "X"],
      earlierLeftOut: 31,
    },
  },
  { id: 2, question: "?", reply: "", ending: "declined", provider: "deepseek", sources: { ...sources, notes: [] } },
  { id: 3, question: "X", reply: "No.", ending: "interrupted", provider: "deepseek", sources: { ...sources, notes: [] } },
];
