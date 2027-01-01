/**
 * campaigns — the list of campaigns and which one is active, shared by every
 * module. The campaigns live in the database; the choice of active one is
 * interface state, so it's kept in localStorage.
 */
import { listCampaigns, type Campaign } from "#lib/api.ts";

const STORAGE_KEY = "shelf.activeCampaign";

export const campaigns = $state<{ list: Campaign[]; loaded: boolean; chosenId: number | null }>({
  list: [],
  loaded: false,
  chosenId: loadChoice(),
});

function loadChoice(): number | null {
  try {
    return Number(localStorage.getItem(STORAGE_KEY)) || null;
  } catch {
    return null;
  }
}

/** The chosen campaign, or the first one if that's gone. Undefined when there are none. */
export function activeCampaign(): Campaign | undefined {
  return campaigns.list.find((campaign) => campaign.id === campaigns.chosenId) ?? campaigns.list[0];
}

export async function loadCampaigns() {
  campaigns.list = await listCampaigns();
  campaigns.loaded = true;
}

export function chooseCampaign(id: number) {
  campaigns.chosenId = id;
  try {
    localStorage.setItem(STORAGE_KEY, String(id));
  } catch {
    // The choice still holds until the app closes.
  }
}
