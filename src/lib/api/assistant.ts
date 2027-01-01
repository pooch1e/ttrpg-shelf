/**
 * Assistant API — the providers and your keys for them. A key only ever goes
 * in: nothing here can read one back.
 */
import { invoke } from "@tauri-apps/api/core";

export type ProviderId = "claude" | "deepseek";

/** Why the assistant couldn't do something. Commands below reject with one of these. */
export type AssistantFailure =
  | { kind: "noKey" | "keyRefused" | "noCredit" | "offline" | "busy" | "tooLong" }
  | { kind: "keychain" | "other"; detail: string };

export const hasProviderKey = (provider: ProviderId) => invoke<boolean>("has_provider_key", { provider });
export const saveProviderKey = (provider: ProviderId, key: string) =>
  invoke<void>("save_provider_key", { provider, key });
export const removeProviderKey = (provider: ProviderId) => invoke<void>("remove_provider_key", { provider });
/** Asks the provider for a word or two, to see whether the key works and has credit. */
export const checkProviderKey = (provider: ProviderId, model: string) =>
  invoke<void>("check_provider_key", { provider, model });
