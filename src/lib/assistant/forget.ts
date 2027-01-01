/**
 * forget — drops what the assistant holds in memory for something that's being
 * deleted. The database can give its ID to the next one made, which mustn't
 * inherit its chat, or the end of a reply that was still being written.
 */
import { forgetChat } from "#lib/assistant/chat.svelte.ts";
import { forgetRecap, forgetRecapsOf } from "#lib/assistant/recap.svelte.ts";

export function forgetCampaign(campaignId: number) {
  forgetChat(campaignId);
  forgetRecapsOf(campaignId);
}

export const forgetSession = forgetRecap;
