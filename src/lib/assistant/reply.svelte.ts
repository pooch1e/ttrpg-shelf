/**
 * reply — one request to the assistant at a time: the text as it arrives, a
 * Stop button, and what went wrong if it failed. Chat and recaps share it.
 */
import { stopAssistant, type ReplyRequest } from "#lib/api.ts";
import { describeProblem, type Problem } from "#lib/assistant/problems.ts";
import { chosenModel, chosenProvider } from "#lib/assistant/provider-choice.svelte.ts";

type Write<Result> = (request: ReplyRequest, onText: (text: string) => void) => Promise<Result>;

export function createReply() {
  let text = $state("");
  let runningId = $state<string | null>(null);
  let provider = $state.raw(chosenProvider());
  let problem = $state.raw<Problem | null>(null);

  return {
    /** What has arrived so far. */
    get text() {
      return text;
    },
    get isWriting() {
      return runningId !== null;
    },
    /** Who was asked last, which can differ from who's chosen now. */
    get provider() {
      return provider;
    },
    get problem() {
      return problem;
    },
    /** Gives back what `write` does, or null if it failed or one is already running. */
    async run<Result>(write: Write<Result>): Promise<Result | null> {
      if (runningId !== null) return null;
      provider = chosenProvider();
      const id = crypto.randomUUID();
      runningId = id;
      text = "";
      problem = null;
      try {
        return await write({ id, provider: provider.id, model: chosenModel() }, (piece) => (text += piece));
      } catch (failure) {
        problem = describeProblem(failure, provider);
        return null;
      } finally {
        runningId = null;
      }
    },
    stop() {
      if (runningId !== null) void stopAssistant(runningId);
    },
    dismissProblem() {
      problem = null;
    },
  };
}
