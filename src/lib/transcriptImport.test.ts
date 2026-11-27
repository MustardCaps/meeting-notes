import { describe, expect, it } from "vitest";
import JSZip from "jszip";
import { parseDocx, parseSrt, parseTranscriptFile, parseVtt } from "./transcriptImport";

const vtt = `WEBVTT

27d3/5-0
00:00:03.838 --> 00:00:07.310
<v Rivera, Sam>So what does the new tool do?
I didn't understand.</v>

27d3/5-1
00:00:07.310 --> 00:00:08.798
<v Rivera, Sam>Can you come again on that?</v>

27d3/6-0
00:00:10.238 --> 00:00:10.718
<v Doe, Jane>No.</v>

27d3/9-0
01:02:03.000 --> 01:02:05.500
<v Doe, Jane>Tom &amp; Jerry</v>
`;

describe("parseVtt", () => {
  it("reads speaker, exact start times, and joins a speaker's cues in a row", () => {
    const lines = parseVtt(vtt);
    expect(lines).toEqual([
      {
        startMs: 3838,
        speaker: "Rivera, Sam",
        text: "So what does the new tool do? I didn't understand. Can you come again on that?",
      },
      { startMs: 10238, speaker: "Doe, Jane", text: "No." },
      { startMs: 3723000, speaker: "Doe, Jane", text: "Tom & Jerry" },
    ]);
  });

  it("skips the WEBVTT header and handles CRLF", () => {
    const lines = parseVtt(vtt.replace(/\n/g, "\r\n"));
    expect(lines).toHaveLength(3);
  });
});

describe("parseSrt", () => {
  it("reads comma timestamps and optional Name: speakers", () => {
    const srt = `1
00:00:01,500 --> 00:00:03,000
Sam: Hello there.

2
00:00:03,000 --> 00:00:04,000
Sam: Still me.

3
00:00:05,000 --> 00:00:06,000
No speaker here.
`;
    expect(parseSrt(srt)).toEqual([
      { startMs: 1500, speaker: "Sam", text: "Hello there. Still me." },
      { startMs: 5000, speaker: null, text: "No speaker here." },
    ]);
  });
});

describe("parseDocx", () => {
  async function makeDocx(paragraphs: string[]): Promise<ArrayBuffer> {
    const body = paragraphs
      .map((p) => `<w:p><w:r><w:t xml:space="preserve">${p}</w:t></w:r></w:p>`)
      .join("");
    const zip = new JSZip();
    zip.file(
      "word/document.xml",
      `<?xml version="1.0"?><w:document xmlns:w="x"><w:body>${body}</w:body></w:document>`,
    );
    return zip.generateAsync({ type: "arraybuffer" });
  }

  it("reads Teams turns and skips the title block", async () => {
    const bytes = await makeDocx([
      "Alex  Jane-20261120_103053-Meeting Transcript",
      "November 19, 2026, 5:00AM",
      "Rivera, Sam started transcription",
      "Rivera, Sam   0:03So what is it? I didn&apos;t understand.",
      "Doe, Jane   0:10No.",
      "Doe, Jane   1:02:03Continued &amp; more.",
    ]);
    expect(await parseDocx(bytes)).toEqual([
      { startMs: 3000, speaker: "Rivera, Sam", text: "So what is it? I didn't understand." },
      { startMs: 10000, speaker: "Doe, Jane", text: "No." },
      { startMs: 3723000, speaker: "Doe, Jane", text: "Continued & more." },
    ]);
  });

  it("adds wrapped paragraphs to the previous turn", async () => {
    const bytes = await makeDocx(["John Doe   0:05First part", "second part of the same turn"]);
    expect(await parseDocx(bytes)).toEqual([
      { startMs: 5000, speaker: "John Doe", text: "First part second part of the same turn" },
    ]);
  });
});

describe("parseTranscriptFile", () => {
  const enc = (s: string) => new TextEncoder().encode(s).buffer as ArrayBuffer;

  it("routes by extension", async () => {
    const txt = await parseTranscriptFile("notes.txt", enc("Sam Rivera  0:00:05\nHello"));
    expect(txt).toEqual([{ startMs: 5000, speaker: "Sam Rivera", text: "Hello" }]);
    const v = await parseTranscriptFile("call.VTT", enc(vtt));
    expect(v[0].speaker).toBe("Rivera, Sam");
  });

  it("rejects unsupported and empty files", async () => {
    await expect(parseTranscriptFile("call.pdf", enc("x"))).rejects.toThrow(/\.vtt, \.srt/);
    await expect(parseTranscriptFile("empty.vtt", enc("WEBVTT\n"))).rejects.toThrow(
      /No transcript lines/,
    );
  });
});
