/**
 * assistant-backend — stands in for the assistant's commands in stories. No
 * story reaches a real provider.
 */
import type { AssistantFailure, ProviderId } from "#lib/api.ts";

export interface AssistantData {
  /** Providers with a key saved. */
  keys?: ProviderId[];
  /** Makes everything that would reach a provider fail this way. */
  failure?: AssistantFailure;
}

export function mockAssistant({ keys = ["claude"], failure }: AssistantData): Record<string, (args: any) => unknown> {
  const providersWithKeys = new Set(keys);

  return {
    has_provider_key: ({ provider }: { provider: ProviderId }) => providersWithKeys.has(provider),
    save_provider_key: ({ provider }: { provider: ProviderId }) => void providersWithKeys.add(provider),
    remove_provider_key: ({ provider }: { provider: ProviderId }) => void providersWithKeys.delete(provider),
    check_provider_key: () => {
      if (failure) throw failure;
    },
  };
}
