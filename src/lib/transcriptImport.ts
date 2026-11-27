import JSZip from "jszip";
import { parsePastedTranscript, type PastedLine } from "./pastedTranscript";

/** Formats the import button accepts. */
export const importExtensions = ["vtt", "srt", "txt", "docx"] as const;

/** "00:00:05.123", "0:05.123", or "00:05,123" to milliseconds. */
function timeToMs(clock: string): number {
  const [hms, frac = "0"] = clock.trim().split(/[.,]/);
  const parts = hms.split(":").map(Number);
  const [h, m, s] = parts.length === 3 ? parts : [0, parts[0], parts[1]];
  return Math.round(((h * 60 + m) * 60 + s) * 1000 + Number(`0.${frac}`) * 1000);
}

function decodeEntities(text: string): string {
  return text
    .replace(/&lt;/g, "<")
    .replace(/&gt;/g, ">")
    .replace(/&quot;/g, '"')
    .replace(/&apos;/g, "'")
    .replace(/&#(\d+);/g, (_, n: string) => String.fromCodePoint(Number(n)))
    .replace(/&amp;/g, "&");
}

/** Joins lines from the same speaker that start within 15 seconds of each other into one turn. */
const MERGE_WINDOW_MS = 15_000;
function mergeTurns(lines: PastedLine[]): PastedLine[] {
  const merged: PastedLine[] = [];
  for (const line of lines) {
    const last = merged[merged.length - 1];
    if (
      last &&
      last.speaker === line.speaker &&
      line.speaker !== null &&
      line.startMs - last.startMs <= MERGE_WINDOW_MS
    ) {
      last.text = `${last.text} ${line.text}`;
    } else {
      merged.push({ ...line });
    }
  }
  return merged;
}

/**
 * Reads a WebVTT file. Each cue's `<v Name>` tag gives the speaker. Cues from the same speaker in
 * a row are joined into one turn.
 */
export function parseVtt(text: string): PastedLine[] {
  const lines: PastedLine[] = [];
  const blocks = text.replace(/\r/g, "").split(/\n\s*\n/);
  for (const block of blocks) {
    const rows = block.split("\n");
    const timing = rows.findIndex((r) => r.includes("-->"));
    if (timing < 0) continue; // header, NOTE, or STYLE block
    const start = rows[timing].split("-->")[0];
    const body = rows
      .slice(timing + 1)
      .join(" ")
      .trim();
    const voice = body.match(/^<v\s+([^>]+)>([\s\S]*)$/);
    const speaker = voice ? voice[1].trim() : null;
    const spoken = (voice ? voice[2] : body).replace(/<\/v>/g, "").replace(/<[^>]+>/g, "");
    const clean = decodeEntities(spoken).replace(/\s+/g, " ").trim();
    if (clean) lines.push({ startMs: timeToMs(start), speaker, text: clean });
  }
  return mergeTurns(lines);
}

/**
 * Reads an SRT file. A line starting with "Name: " gives the speaker when there is one. Cues from
 * the same speaker in a row are joined into one turn.
 */
export function parseSrt(text: string): PastedLine[] {
  const lines: PastedLine[] = [];
  const blocks = text.replace(/\r/g, "").split(/\n\s*\n/);
  for (const block of blocks) {
    const rows = block.split("\n");
    const timing = rows.findIndex((r) => r.includes("-->"));
    if (timing < 0) continue;
    const start = rows[timing].split("-->")[0];
    const body = decodeEntities(
      rows
        .slice(timing + 1)
        .join(" ")
        .replace(/<[^>]+>/g, ""),
    )
      .replace(/\s+/g, " ")
      .trim();
    const named = body.match(/^([^:]{1,40}):\s+(.+)$/);
    const speaker = named ? named[1].trim() : null;
    const spoken = named ? named[2] : body;
    if (spoken) lines.push({ startMs: timeToMs(start), speaker, text: spoken });
  }
  return mergeTurns(lines);
}

/** A Teams Word export: one paragraph per turn, "Last, First   m:ss" then the words. */
const docxTurn = /^(.+?)\s{2,}(\d{1,2}:\d{2}(?::\d{2})?)(.*)$/;

/**
 * Reads the text of a Word transcript. Paragraphs before the first speaker turn (the title and
 * "started transcription" lines) are skipped.
 */
export async function parseDocx(bytes: ArrayBuffer): Promise<PastedLine[]> {
  const zip = await JSZip.loadAsync(bytes);
  const xml = await zip.file("word/document.xml")?.async("string");
  if (!xml) throw new Error("This Word file has no document text.");
  const paragraphs = xml.match(/<w:p[\s>][\s\S]*?<\/w:p>/g) ?? [];
  const lines: PastedLine[] = [];
  for (const p of paragraphs) {
    const raw = [...p.matchAll(/<w:t(?:\s[^>]*)?>([^<]*)<\/w:t>/g)].map((m) => m[1]).join("");
    // Keep the original spacing here: the two spaces before the time mark the speaker line.
    const text = decodeEntities(raw).trim();
    if (!text) continue;
    const turn = text.match(docxTurn);
    if (turn) {
      const spoken = turn[3].replace(/\s+/g, " ").trim();
      lines.push({ startMs: timeToMs(turn[2]), speaker: turn[1].trim(), text: spoken });
    } else if (lines.length > 0) {
      // Continuation of the previous turn.
      lines[lines.length - 1].text += ` ${text.replace(/\s+/g, " ")}`;
    }
  }
  return mergeTurns(lines);
}

/** Parses a picked file into transcript lines, based on its extension. */
export async function parseTranscriptFile(name: string, bytes: ArrayBuffer): Promise<PastedLine[]> {
  const ext = name.split(".").pop()?.toLowerCase() ?? "";
  let lines: PastedLine[];
  if (ext === "vtt") lines = parseVtt(new TextDecoder().decode(bytes));
  else if (ext === "srt") lines = parseSrt(new TextDecoder().decode(bytes));
  else if (ext === "txt") lines = parsePastedTranscript(new TextDecoder().decode(bytes));
  else if (ext === "docx") lines = await parseDocx(bytes);
  else throw new Error("Choose a .vtt, .srt, .txt, or .docx file.");
  if (lines.length === 0) throw new Error("No transcript lines were found in that file.");
  return lines;
}
