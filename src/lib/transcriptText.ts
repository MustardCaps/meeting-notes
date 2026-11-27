import { formatClock } from "./audioFormat";
import type { TranscriptSegment } from "../types/transcript";

/** Plain text for copying: one line per segment, as "[0:05] Me: words". */
export function transcriptToText(segments: TranscriptSegment[]): string {
  return segments
    .map((seg) => {
      const who = seg.speaker ? `${seg.speaker}: ` : "";
      return `[${formatClock(seg.startMs)}] ${who}${seg.text}`;
    })
    .join("\n");
}
