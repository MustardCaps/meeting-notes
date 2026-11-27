/** One line of a pasted transcript, ready to save. */
export interface PastedLine {
  startMs: number;
  speaker: string | null;
  text: string;
}

// Teams copies a speaker and time on one line: "Sam Rivera  0:00:05".
const headerLine = /^(.{1,60}?)\s+(\d{1,2}:\d{2}(?::\d{2})?)$/;
// Some copies use "Name: words".
const namedLine = /^([^:]{1,40}):\s+(.+)$/;

/** "0:00:05" or "5:12" to milliseconds. */
function clockToMs(clock: string): number {
  const parts = clock.split(":").map(Number);
  const [h, m, s] = parts.length === 3 ? parts : [0, parts[0], parts[1]];
  return ((h * 60 + m) * 60 + s) * 1000;
}

/**
 * Splits a pasted transcript into lines. A "Name  time" line sets the speaker and time for the
 * text under it. A "Name: words" line is one line by that name. Any other line is text from the
 * last speaker, or no speaker at all.
 */
export function parsePastedTranscript(text: string): PastedLine[] {
  const lines: PastedLine[] = [];
  let speaker: string | null = null;
  let startMs = 0;
  for (const raw of text.split(/\r?\n/)) {
    const line = raw.trim();
    if (!line) continue;
    const header = line.match(headerLine);
    if (header) {
      speaker = header[1].trim();
      startMs = clockToMs(header[2]);
      continue;
    }
    const named = line.match(namedLine);
    if (named) {
      lines.push({ startMs, speaker: named[1].trim(), text: named[2].trim() });
      continue;
    }
    lines.push({ startMs, speaker, text: line });
  }
  return lines;
}
