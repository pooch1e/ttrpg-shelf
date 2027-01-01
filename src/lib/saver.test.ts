/**
 * Tests for saver — saves start at once, run one at a time, always finish with
 * the newest value, and keep going after a failure.
 */
import { describe, expect, it, vi } from "vitest";
import { createSaver, savesFinished } from "./saver";

/** A save that finishes only when told to. */
function slowSave() {
  const started: string[] = [];
  const finish: ((err?: Error) => void)[] = [];
  const save = (value: string) =>
    new Promise<void>((resolve, reject) => {
      started.push(value);
      finish.push((err) => (err ? reject(err) : resolve()));
    });
  return { started, finish, save };
}

const settle = () => new Promise((resolve) => setTimeout(resolve));

describe("createSaver", () => {
  it("saves the first change at once", async () => {
    const { started, finish, save } = slowSave();
    createSaver(save, () => {})("a");
    expect(started).toEqual(["a"]);
    finish[0]();
    await savesFinished();
  });

  it("combines changes made during a save, keeping the newest", async () => {
    const { started, finish, save } = slowSave();
    const queue = createSaver(save, () => {});
    for (const text of ["a", "ab", "abc"]) queue(text);
    expect(started).toEqual(["a"]);
    finish[0]();
    await settle();
    expect(started).toEqual(["a", "abc"]);
    finish[1]();
    await savesFinished();
  });

  it("saves again after going quiet", async () => {
    const save = vi.fn(async () => {});
    const queue = createSaver(save, () => {});
    queue("a");
    await savesFinished();
    queue("b");
    await savesFinished();
    expect(save.mock.calls).toEqual([["a"], ["b"]]);
  });

  it("reports a failure, still saves what came after it, and then clears it", async () => {
    const { finish, save } = slowSave();
    const results: unknown[] = [];
    const queue = createSaver(save, (err) => results.push(err));
    const broken = new Error("disk full");
    queue("a");
    queue("ab");
    finish[0](broken);
    await settle();
    finish[1]();
    await savesFinished();
    expect(results).toEqual([broken, null]);
  });
});

describe("savesFinished", () => {
  it("waits for every saver, including changes still queued", async () => {
    const one = slowSave();
    const two = slowSave();
    const queue = createSaver(one.save, () => {});
    queue("a");
    queue("ab");
    createSaver(two.save, () => {})("x");
    let done = false;
    const waiting = savesFinished().then(() => (done = true));
    one.finish[0]();
    two.finish[0]();
    await settle();
    expect(done).toBe(false);
    one.finish[1]();
    await waiting;
    expect(one.started).toEqual(["a", "ab"]);
  });

  it("returns straight away when nothing is saving", async () => {
    await savesFinished();
  });
});
