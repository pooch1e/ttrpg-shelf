/**
 * Tests for forget — a new campaign or session with an old one's ID starts clean.
 */
import { beforeEach, describe, expect, it, vi } from "vitest";
import * as api from "#lib/api.ts";
import { chatFor } from "./chat.svelte";
import { forgetCampaign, forgetSession } from "./forget";
import { recapFor } from "./recap.svelte";

vi.mock("#lib/api.ts", async (importOriginal) => ({
  ...(await importOriginal<typeof api>()),
  stopAssistant: vi.fn(async () => {}),
  askAssistant: vi.fn(() => new Promise(() => {})),
  writeRecap: vi.fn(() => new Promise(() => {})),
}));

beforeEach(() => void vi.clearAllMocks());

describe("forgetting", () => {
  it("stops and drops a campaign's chat and recaps, and no others", () => {
    const chat = chatFor(1);
    chat.question = "Who is Mira?";
    void chat.send();
    const [recap, otherRecap] = [recapFor({ id: 10, campaignId: 1 }), recapFor({ id: 20, campaignId: 2 })];
    const otherChat = chatFor(2);
    void recap.write();

    forgetCampaign(1);
    expect(api.stopAssistant).toHaveBeenCalledTimes(2);
    expect(chatFor(1)).not.toBe(chat);
    expect(recapFor({ id: 10, campaignId: 1 })).not.toBe(recap);
    expect(chatFor(2)).toBe(otherChat);
    expect(recapFor({ id: 20, campaignId: 2 })).toBe(otherRecap);
  });

  it("stops and drops one session's recap", () => {
    const [recap, otherRecap] = [recapFor({ id: 30, campaignId: 3 }), recapFor({ id: 31, campaignId: 3 })];
    void recap.write();
    forgetSession(30);
    expect(api.stopAssistant).toHaveBeenCalledOnce();
    expect(recapFor({ id: 30, campaignId: 3 })).not.toBe(recap);
    expect(recapFor({ id: 31, campaignId: 3 })).toBe(otherRecap);
  });
});
