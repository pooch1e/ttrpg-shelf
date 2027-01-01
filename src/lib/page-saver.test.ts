/**
 * Tests for page-saver — one save once scrolling settles, and none lost when
 * the book closes first.
 */
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { createPageSaver } from "./page-saver";

beforeEach(() => void vi.useFakeTimers());
afterEach(() => void vi.useRealTimers());

function saverWithLog() {
  const savedPages: number[] = [];
  return { savedPages, pageSaver: createPageSaver((page) => savedPages.push(page), 800) };
}

it("saves only the page where scrolling settles", () => {
  const { savedPages, pageSaver } = saverWithLog();
  pageSaver.saveSoon(2);
  vi.advanceTimersByTime(799);
  pageSaver.saveSoon(3);
  vi.advanceTimersByTime(799);
  expect(savedPages).toEqual([]);
  vi.advanceTimersByTime(1);
  expect(savedPages).toEqual([3]);
});

it("saves at once when asked, and not again later", () => {
  const { savedPages, pageSaver } = saverWithLog();
  pageSaver.saveSoon(4);
  pageSaver.saveNow();
  expect(savedPages).toEqual([4]);
  vi.advanceTimersByTime(5000);
  pageSaver.saveNow();
  expect(savedPages).toEqual([4]);
});
