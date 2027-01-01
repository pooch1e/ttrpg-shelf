/**
 * Tests for replies — an incomplete reply always says so, and notes get short titles.
 */
import { describe, expect, it } from "vitest";
import { describeEnding, titleFromQuestion } from "./replies";

describe("describeEnding", () => {
  it("says nothing about a complete reply", () => {
    expect(describeEnding("finished", "Claude")).toBeNull();
  });

  it("explains each way a reply can fall short", () => {
    expect(describeEnding("stopped", "Claude")).toBe("You stopped this.");
    expect(describeEnding("cutShort", "Claude")).toBe("Cut short, because it reached the length limit.");
    expect(describeEnding("interrupted", "Claude")).toBe("Cut short, because the connection to Claude was lost.");
    expect(describeEnding("declined", "DeepSeek")).toBe(
      "DeepSeek declined to write this. Different wording may help.",
    );
  });
});

describe("titleFromQuestion", () => {
  it("uses a short question as it is", () => {
    expect(titleFromQuestion("Describe the airlock")).toBe("Describe the airlock");
  });

  it("uses only the first line", () => {
    expect(titleFromQuestion("Describe the airlock\nIt's flooded")).toBe("Describe the airlock");
  });

  it("cuts a long one between words", () => {
    expect(titleFromQuestion("Describe the market under the glass dunes at the hour when the lanterns go out")).toBe(
      "Describe the market under the glass dunes at the hour when…",
    );
  });

  it("cuts a long one without spaces anywhere", () => {
    expect(titleFromQuestion("x".repeat(80))).toBe(`${"x".repeat(60)}…`);
  });
});
