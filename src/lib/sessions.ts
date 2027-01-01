/**
 * sessions — names sessions for lists and menus, and works out sensible
 * details for the next one.
 */
import type { Session, SessionDetails } from "./api";
import { formatDay } from "./format";

/** For example "Session 3: The vault (8 Dec 2026)". */
export function sessionLabel({ number, date, title }: SessionDetails): string {
  return `Session ${number}${title && `: ${title}`} (${formatDay(date)})`;
}

/** One after the highest number so far, played today. */
export function nextSession(sessions: Session[], today = new Date()): SessionDetails {
  const twoDigits = (value: number) => String(value).padStart(2, "0");
  return {
    number: Math.max(0, ...sessions.map((session) => session.number)) + 1,
    // Not toISOString, which gives the date in UTC and so can be a day out.
    date: `${today.getFullYear()}-${twoDigits(today.getMonth() + 1)}-${twoDigits(today.getDate())}`,
    title: "",
  };
}

/** What to ask before deleting a session, including what would go with it. */
export function deleteSessionQuestion({ number, hasRecapMaterial }: Session): string {
  const lost = hasRecapMaterial ? " Its transcript and any unsaved recap are deleted." : "";
  return `Delete session ${number}? Its notes stay, and move to the campaign.${lost}`;
}
