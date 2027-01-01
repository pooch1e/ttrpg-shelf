/**
 * dice-history — the latest rolls, newest first, remembered between launches.
 */
import type { Roll } from "./dice";

const STORAGE_KEY = "shelf.diceHistory";
const MAX_ROLLS = 20;

export function addToHistory(history: Roll[], newest: Roll): Roll[] {
  return [newest, ...history].slice(0, MAX_ROLLS);
}

export function loadHistory(): Roll[] {
  try {
    const saved: unknown = JSON.parse(localStorage.getItem(STORAGE_KEY) ?? "[]");
    return Array.isArray(saved) ? saved.filter(isRoll).slice(0, MAX_ROLLS) : [];
  } catch {
    return [];
  }
}

export function saveHistory(history: Roll[]) {
  try {
    localStorage.setItem(STORAGE_KEY, JSON.stringify(history));
  } catch {
    // Losing history between launches is harmless.
  }
}

/** Saved history is untrusted: an older or hand-edited entry must not break rendering. */
function isRoll(value: unknown): value is Roll {
  const roll = value as Roll;
  return (
    typeof roll?.total === "number" &&
    typeof roll.expression === "string" &&
    Array.isArray(roll.terms) &&
    roll.terms.every((part) => part?.term && Array.isArray(part.dice))
  );
}
