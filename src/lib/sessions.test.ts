/**
 * Tests for sessions — labels and the suggested details of the next session.
 */
import { describe, expect, it, vi } from "vitest";
import type { Session } from "./api";
import { formatDay } from "./format";
import { deleteSessionQuestion, nextSession, sessionLabel } from "./sessions";

// Behind UTC, where reading a day as UTC midnight shows the day before. Set before
// anything loads, because date formats keep the zone they were made in.
vi.hoisted(() => vi.stubEnv("TZ", "America/Los_Angeles"));

const session = (number: number): Session => ({ id: number, campaignId: 1, number, date: "2026-12-08", title: "", hasRecapMaterial: false });

describe("sessionLabel", () => {
  it("includes the title only when there is one", () => {
    const day = formatDay("2026-12-08");
    expect(sessionLabel(session(3))).toBe(`Session 3 (${day})`);
    expect(sessionLabel({ ...session(3), title: "The vault" })).toBe(`Session 3: The vault (${day})`);
  });
});

describe("formatDay", () => {
  it("shows the day that was saved, whatever the time zone", () => {
    const inUtc = new Intl.DateTimeFormat(undefined, { dateStyle: "medium", timeZone: "UTC" });
    expect(formatDay("2026-12-08")).toBe(inUtc.format(Date.UTC(2026, 11, 8)));
  });
});

describe("nextSession", () => {
  it("starts at 1 and then follows the highest number", () => {
    expect(nextSession([]).number).toBe(1);
    expect(nextSession([session(2), session(7), session(3)]).number).toBe(8);
  });

  it("uses today's date where you are, even just after midnight", () => {
    expect(nextSession([], new Date(2027, 0, 1, 0, 5)).date).toBe("2027-01-01");
    expect(nextSession([], new Date(2027, 0, 1, 23, 55)).date).toBe("2027-01-01");
  });
});

describe("deleteSessionQuestion", () => {
  it("says what happens to the notes", () => {
    expect(deleteSessionQuestion(session(3))).toBe("Delete session 3? Its notes stay, and move to the campaign.");
  });

  it("warns about a transcript or an unsaved recap", () => {
    expect(deleteSessionQuestion({ ...session(3), hasRecapMaterial: true })).toBe(
      "Delete session 3? Its notes stay, and move to the campaign. Its transcript and any unsaved recap are deleted.",
    );
  });
});
