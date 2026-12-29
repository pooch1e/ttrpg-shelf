/**
 * theme — the light, dark or follow-the-system choice, remembered between
 * launches. app.html applies the saved choice before the first paint; this
 * module handles changes and keeps the native title bar in step.
 */
import { isTauri } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";

export type ThemeChoice = "system" | "light" | "dark";

const STORAGE_KEY = "shelf.theme";
const NEXT: Record<ThemeChoice, ThemeChoice> = { system: "light", light: "dark", dark: "system" };

export const theme = $state<{ choice: ThemeChoice }>({ choice: load() });

function load(): ThemeChoice {
  try {
    const saved = localStorage.getItem(STORAGE_KEY);
    return saved === "light" || saved === "dark" ? saved : "system";
  } catch {
    return "system";
  }
}

/** Matches the native title bar to the choice. Call once at startup. */
export async function syncWindowTheme() {
  if (!isTauri()) return;
  try {
    await getCurrentWindow().setTheme(theme.choice === "system" ? null : theme.choice);
  } catch (err) {
    console.error("setting the window theme failed", err);
  }
}

export function setTheme(choice: ThemeChoice) {
  theme.choice = choice;
  if (choice === "system") delete document.documentElement.dataset.theme;
  else document.documentElement.dataset.theme = choice;
  try {
    localStorage.setItem(STORAGE_KEY, choice);
  } catch {
    // Not remembering the theme is harmless.
  }
  void syncWindowTheme();
}

export function cycleTheme() {
  setTheme(NEXT[theme.choice]);
}
