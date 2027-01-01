/**
 * library-sort — the orders books can be listed in, and the one last chosen,
 * remembered between launches.
 */
import type { SortKey } from "./api";

const STORAGE_KEY = "shelf.sort";

const SORT_LABELS: Record<SortKey, string> = {
  title: "Title",
  dateAdded: "Date added",
  lastOpened: "Last opened",
  size: "Size",
};

export const SORT_OPTIONS = (Object.keys(SORT_LABELS) as SortKey[]).map((value) => ({
  value,
  label: SORT_LABELS[value],
}));

export function loadSort(): SortKey {
  try {
    const saved = localStorage.getItem(STORAGE_KEY);
    if (saved && saved in SORT_LABELS) return saved as SortKey;
  } catch {
    // Storage can be unavailable; the default sort is fine.
  }
  return "title";
}

export function saveSort(sort: SortKey) {
  try {
    localStorage.setItem(STORAGE_KEY, sort);
  } catch {
    // Not remembering the sort is harmless.
  }
}
