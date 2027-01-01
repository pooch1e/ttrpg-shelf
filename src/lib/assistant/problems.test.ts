/**
 * Tests for problems — each failure names the provider and offers the thing
 * that would fix it.
 */
import { describe, expect, it } from "vitest";
import { describeProblem } from "./problems";

const claude = { name: "Claude" };

describe("describeProblem", () => {
  it("sends problems with the key to settings", () => {
    expect(describeProblem({ kind: "noKey" }, claude)).toEqual({
      text: "Add a key for Claude to use the assistant.",
      remedy: "settings",
    });
    expect(describeProblem({ kind: "keyRefused" }, claude)).toEqual({
      text: "Claude didn't accept this key.",
      remedy: "settings",
    });
  });

  it("sends an empty account to billing", () => {
    expect(describeProblem({ kind: "noCredit" }, { name: "DeepSeek" })).toEqual({
      text: "Your DeepSeek account has no credit left, or has reached its spending limit.",
      remedy: "billing",
    });
  });

  it("offers to try again when waiting could help", () => {
    expect(describeProblem({ kind: "offline" }, claude)).toEqual({
      text: "Couldn't reach Claude. Check your internet connection.",
      remedy: "retry",
    });
    expect(describeProblem({ kind: "busy" }, claude)).toEqual({
      text: "Claude is too busy to answer right now.",
      remedy: "retry",
    });
  });

  it("offers nothing when trying again would fail the same way", () => {
    expect(describeProblem({ kind: "tooLong" }, claude)).toEqual({
      text: "That's more text than Claude can take at once.",
      remedy: null,
    });
  });

  it("says when the provider declined", () => {
    expect(describeProblem({ kind: "declined" }, claude)).toEqual({
      text: "Claude declined to write this. Different wording may help.",
      remedy: null,
    });
  });

  it("passes on what the keychain or provider said", () => {
    expect(describeProblem({ kind: "keychain", detail: "locked" }, claude)).toEqual({
      text: "The keychain couldn't be used: locked",
      remedy: "retry",
    });
    expect(describeProblem({ kind: "other", detail: "model: x" }, claude)).toEqual({
      text: "Claude couldn't do that: model: x",
      remedy: "retry",
    });
  });

  it("doesn't blame the provider for an error inside Shelf", () => {
    expect(describeProblem({ kind: "shelf", detail: "no campaign with id 7" }, claude)).toEqual({
      text: "no campaign with id 7",
      remedy: "retry",
    });
  });

  it("shows any other error as it is", () => {
    expect(describeProblem(new Error("no campaign with id 7"), claude)).toEqual({
      text: "no campaign with id 7",
      remedy: "retry",
    });
  });
});
