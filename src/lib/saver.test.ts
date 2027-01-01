/**
 * Tests for saver — saves start at once, run one at a time, always finish with
 * the newest value, and keep going after a failure.
 */
import { describe, expect, it, vi } from "vitest";
import { createSaver, savesFinished } from "./saver";

/** A save that finishes only when told to. */
function slowSave() {
  const started: string[] = [];
  const finish: ((problem?: Error) => void)[] = [];
  const save = (value: string) =>
    new Promise<void>((resolve, reject) => {
      started.push(value);
      finish.push((problem) => (problem ? reject(problem) : resolve()));
    });
  return { started, finish, save };
}

const settleAll = () => new Promise((resolve) => setTimeout(resolve));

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
    const queueSave = createSaver(save, () => {});
    for (const text of ["a", "ab", "abc"]) queueSave(text);
    expect(started).toEqual(["a"]);
    finish[0]();
    await settleAll();
    expect(started).toEqual(["a", "abc"]);
    finish[1]();
    await savesFinished();
  });

  it("saves again after going quiet", async () => {
    const save = vi.fn(async () => {});
    const queueSave = createSaver(save, () => {});
    queueSave("a");
    await savesFinished();
    queueSave("b");
    await savesFinished();
    expect(save.mock.calls).toEqual([["a"], ["b"]]);
  });

  it("reports a failure, still saves what came after it, and then clears it", async () => {
    const { finish, save } = slowSave();
    const results: unknown[] = [];
    const queueSave = createSaver(save, (problem) => results.push(problem));
    const diskFull = new Error("disk full");
    queueSave("a");
    queueSave("ab");
    finish[0](diskFull);
    await settleAll();
    finish[1]();
    await savesFinished();
    expect(results).toEqual([diskFull, null]);
  });
});

describe("savesFinished", () => {
  it("waits for every saver, including changes still queued", async () => {
    const firstStore = slowSave();
    const secondStore = slowSave();
    const queueSave = createSaver(firstStore.save, () => {});
    queueSave("a");
    queueSave("ab");
    createSaver(secondStore.save, () => {})("x");
    let isFinished = false;
    const waiting = savesFinished().then(() => (isFinished = true));
    firstStore.finish[0]();
    secondStore.finish[0]();
    await settleAll();
    expect(isFinished).toBe(false);
    firstStore.finish[1]();
    await waiting;
    expect(firstStore.started).toEqual(["a", "ab"]);
  });

  it("returns straight away when nothing is saving", async () => {
    await savesFinished();
  });
});
