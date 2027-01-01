/**
 * problems — words what went wrong with the assistant, and says what the
 * person can do next.
 */
import { errorMessage, type AssistantFailure } from "#lib/api.ts";
import type { Provider } from "#lib/assistant/providers.ts";

export interface Problem {
  text: string;
  /** What would fix it, for the button or link beside the text. */
  remedy: "settings" | "billing" | "retry" | null;
}

export function describeProblem(failure: unknown, { name }: Pick<Provider, "name">): Problem {
  if (!isAssistantFailure(failure)) return { text: errorMessage(failure), remedy: "retry" };
  switch (failure.kind) {
    case "noKey":
      return { text: `Add a key for ${name} to use the assistant.`, remedy: "settings" };
    case "keyRefused":
      return { text: `${name} didn't accept this key.`, remedy: "settings" };
    case "noCredit":
      return {
        text: `Your ${name} account has no credit left, or has reached its spending limit.`,
        remedy: "billing",
      };
    case "offline":
      return { text: `Couldn't reach ${name}. Check your internet connection.`, remedy: "retry" };
    case "busy":
      return { text: `${name} is too busy to answer right now.`, remedy: "retry" };
    case "tooLong":
      return { text: `That's more text than ${name} can take at once.`, remedy: null };
    case "declined":
      return { text: `${name} declined to write this. Different wording may help.`, remedy: null };
    case "shelf":
      return { text: failure.detail, remedy: "retry" };
    case "keychain":
      return { text: `The keychain couldn't be used: ${failure.detail}`, remedy: "retry" };
    case "other":
      return { text: `${name} couldn't do that: ${failure.detail}`, remedy: "retry" };
  }
}

/** Errors from the database and from the interface itself have no kind. */
function isAssistantFailure(failure: unknown): failure is AssistantFailure {
  return typeof failure === "object" && failure !== null && "kind" in failure;
}
