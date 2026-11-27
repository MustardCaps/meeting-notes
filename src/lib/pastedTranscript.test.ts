import { describe, expect, it } from "vitest";
import { parsePastedTranscript } from "./pastedTranscript";

describe("parsePastedTranscript", () => {
  it("reads Teams speaker and time lines", () => {
    const lines = parsePastedTranscript(
      "Sam Rivera  0:00:05\nHello there.\nMore from Sam.\nAlex Kim  0:01:10\nHi Sam.",
    );
    expect(lines).toEqual([
      { startMs: 5000, speaker: "Sam Rivera", text: "Hello there." },
      { startMs: 5000, speaker: "Sam Rivera", text: "More from Sam." },
      { startMs: 70000, speaker: "Alex Kim", text: "Hi Sam." },
    ]);
  });

  it("reads Name: text lines and plain lines", () => {
    const lines = parsePastedTranscript("Ann: Let's start.\n\nSome plain line");
    expect(lines).toEqual([
      { startMs: 0, speaker: "Ann", text: "Let's start." },
      { startMs: 0, speaker: null, text: "Some plain line" },
    ]);
  });

  it("returns nothing for blank text", () => {
    expect(parsePastedTranscript("  \n\n ")).toEqual([]);
  });
});
