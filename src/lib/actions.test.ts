/**
 * Tests for actions — a failure is kept as a message to show, and the next
 * action starts with a clean slate.
 */
import { describe, expect, it } from "vitest";
import { createActionRunner } from "./actions.svelte";

const fail = () => Promise.reject("no campaign with id 7");

describe("createActionRunner", () => {
  it("has nothing to report while actions work", async () => {
    const actions = createActionRunner();
    let hasRun = false;
    await actions.run(async () => void (hasRun = true));
    expect(hasRun).toBe(true);
    expect(actions.error).toBeNull();
  });

  it("keeps the message of an action that fails, without throwing", async () => {
    const actions = createActionRunner();
    await actions.run(fail);
    expect(actions.error).toBe("no campaign with id 7");
  });

  it("clears the message as soon as another action starts", async () => {
    const actions = createActionRunner();
    await actions.run(fail);
    const running = actions.run(async () => {});
    expect(actions.error).toBeNull();
    await running;
  });
});
