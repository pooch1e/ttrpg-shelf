/**
 * Tests for reply — text builds up as it arrives, only one runs at a time, and
 * Stop names the one that's running.
 */
import { beforeEach, describe, expect, it, vi } from "vitest";
import * as api from "#lib/api.ts";
import { chooseProvider } from "./provider-choice.svelte";
import { createReply } from "./reply.svelte";

vi.mock("#lib/api.ts", async (importOriginal) => ({
  ...(await importOriginal<typeof api>()),
  stopAssistant: vi.fn(async () => {}),
}));

/** A request that sends text and finishes only when told to. */
function slowWrite() {
  const controls = {} as {
    request: api.ReplyRequest;
    send: (text: string) => void;
    finish: (result: string) => void;
    fail: (failure: unknown) => void;
  };
  const write = (request: api.ReplyRequest, send: (text: string) => void) =>
    new Promise<string>((finish, fail) => Object.assign(controls, { request, send, finish, fail }));
  return { controls, write };
}

beforeEach(() => {
  vi.clearAllMocks();
  chooseProvider("claude");
});

describe("createReply", () => {
  it("shows text as it arrives, and starts afresh each time", async () => {
    const reply = createReply();
    const first = slowWrite();
    const running = reply.run(first.write);
    expect(reply.isWriting).toBe(true);
    first.controls.send("On the ");
    first.controls.send("ferry.");
    expect(reply.text).toBe("On the ferry.");
    first.controls.finish("saved");
    expect(await running).toBe("saved");
    expect(reply.isWriting).toBe(false);

    void reply.run(slowWrite().write);
    expect(reply.text).toBe("");
  });

  it("asks the chosen provider and model, with a new ID each time", async () => {
    const reply = createReply();
    const first = slowWrite();
    const running = reply.run(first.write);
    first.controls.finish("");
    await running;
    chooseProvider("deepseek");
    const second = slowWrite();
    void reply.run(second.write);
    expect(first.controls.request).toMatchObject({ provider: "claude", model: "claude-haiku-5-5" });
    expect(second.controls.request).toMatchObject({ provider: "deepseek", model: "deepseek-flash" });
    expect(second.controls.request.id).not.toBe(first.controls.request.id);
  });

  it("runs one at a time", async () => {
    const reply = createReply();
    void reply.run(slowWrite().write);
    const second = vi.fn();
    expect(await reply.run(second)).toBeNull();
    expect(second).not.toHaveBeenCalled();
    expect(reply.isWriting).toBe(true);
  });

  it("stops the one that's running", () => {
    const reply = createReply();
    reply.stop();
    expect(api.stopAssistant).not.toHaveBeenCalled();
    const { controls, write } = slowWrite();
    void reply.run(write);
    reply.stop();
    expect(api.stopAssistant).toHaveBeenCalledExactlyOnceWith(controls.request.id);
  });

  it("explains a failure by the provider that was asked, until the next try", async () => {
    const reply = createReply();
    const { controls, write } = slowWrite();
    const running = reply.run(write);
    chooseProvider("deepseek");
    controls.fail({ kind: "busy" });
    expect(await running).toBeNull();
    expect(reply.isWriting).toBe(false);
    expect(reply.problem?.text).toBe("Claude is too busy to answer right now.");
    expect(reply.provider.name).toBe("Claude");
    void reply.run(slowWrite().write);
    expect(reply.problem).toBeNull();
  });
});
