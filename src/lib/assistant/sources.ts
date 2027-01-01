/**
 * sources — puts into words what went with a question, so you can see what the
 * assistant knew when it answered.
 */
import type { Sources } from "#lib/api.ts";
import { plural } from "#lib/format.ts";

const countOf = (titles: string[], noun: string) => titles.length > 0 && plural(titles.length, noun);

/** One line, such as "Used: brief, 4 characters, 12 notes". */
export function summariseSources(sources: Sources): string {
  const counts = [
    sources.hasBrief && "brief",
    countOf(sources.characters, "character"),
    countOf(sources.recaps, "recap"),
    countOf(sources.notes, "note"),
  ].filter(Boolean);
  const leftOut = sources.leftOut.length + sources.earlierLeftOut;
  const used = `Used: ${counts.join(", ") || "only your question"}`;
  return leftOut > 0 ? `${used}. ${leftOut} left out` : used;
}

export interface SourceList {
  heading: string;
  titles: string[];
}

/** Everything by name, leaving out headings with nothing under them. */
export function listSources(sources: Sources): SourceList[] {
  const earlier = sources.earlierLeftOut > 0 ? [plural(sources.earlierLeftOut, "earlier question")] : [];
  return [
    { heading: "Characters", titles: sources.characters },
    { heading: "Recaps", titles: sources.recaps },
    { heading: "Notes", titles: sources.notes },
    { heading: "Left out to save space", titles: [...sources.leftOut, ...earlier] },
  ].filter(({ titles }) => titles.length > 0);
}
