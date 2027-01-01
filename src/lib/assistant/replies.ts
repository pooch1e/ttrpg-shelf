/**
 * replies — wording for replies: why one isn't complete, and what to call one
 * that's saved as a note.
 */
import type { Ending } from "#lib/api.ts";

/** Null for a reply that finished. */
export function describeEnding(ending: Ending, providerName: string): string | null {
  switch (ending) {
    case "finished":
      return null;
    case "stopped":
      return "You stopped this.";
    case "cutShort":
      return "Cut short, because it reached the length limit.";
    case "interrupted":
      return `Cut short, because the connection to ${providerName} was lost.`;
    case "declined":
      return `${providerName} declined to write this. Different wording may help.`;
  }
}

const LONGEST_TITLE = 60;

/** The question's first line, cut at a word if it's long. */
export function titleFromQuestion(question: string): string {
  const firstLine = question.split("\n", 1)[0];
  if (firstLine.length <= LONGEST_TITLE) return firstLine;
  const start = firstLine.slice(0, LONGEST_TITLE);
  const lastSpace = start.lastIndexOf(" ");
  return `${lastSpace > 0 ? start.slice(0, lastSpace) : start}…`;
}
