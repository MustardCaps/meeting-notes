import { describe, expect, it } from "vitest";
import { transcriptToText } from "./transcriptText";
import type { TranscriptSegment } from "../types/transcript";

describe("transcriptToText", () => {
  it("writes one line per segment with time and speaker", () => {
    const segments = [
      { id: "1", startMs: 5000, text: "Hello", speaker: "Me" },
      { id: "2", startMs: 65000, text: "Hi back", speaker: null },
    ] as unknown as TranscriptSegment[];
    const text = transcriptToText(segments);
    expect(text.split("\n")).toHaveLength(2);
    expect(text).toContain("Me: Hello");
    expect(text).toContain("Hi back");
    expect(text.split("\n")[1].startsWith("[")).toBe(true);
  });
});
