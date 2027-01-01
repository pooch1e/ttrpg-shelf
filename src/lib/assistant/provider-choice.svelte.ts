/**
 * provider-choice — which provider the assistant uses, and which of its models,
 * remembered between launches.
 */
import type { ProviderId } from "#lib/api.ts";
import { PROVIDERS, type Provider } from "#lib/assistant/providers.ts";

const STORAGE_KEY = "shelf.assistant";

interface Choice {
  provider: ProviderId;
  /** Only for providers whose model someone has changed. */
  models: Partial<Record<ProviderId, string>>;
}

const choice = $state<Choice>(load());

/** Saved choices are untrusted, so anything unexpected falls back to the default. */
function load(): Choice {
  try {
    const saved = JSON.parse(localStorage.getItem(STORAGE_KEY) ?? "{}");
    return {
      provider: Object.hasOwn(PROVIDERS, saved.provider) ? saved.provider : "claude",
      models: { ...saved.models },
    };
  } catch {
    return { provider: "claude", models: {} };
  }
}

function save() {
  try {
    localStorage.setItem(STORAGE_KEY, JSON.stringify(choice));
  } catch {
    // The choice still holds until the app closes.
  }
}

export function chosenProvider(): Provider {
  return PROVIDERS[choice.provider];
}

/** The chosen provider's model, as an ID to send. */
export function chosenModel(): string {
  const { id: provider, models } = chosenProvider();
  return (models.find(({ id }) => id === choice.models[provider]) ?? models[0]).id;
}

export function chooseProvider(id: ProviderId) {
  choice.provider = id;
  save();
}

/** Sets the model for the chosen provider. */
export function chooseModel(id: string) {
  choice.models[choice.provider] = id;
  save();
}
