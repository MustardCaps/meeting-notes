/**
 * Title for a saved "Ask about this project" answer: the first words of the question, or
 * "<project> summary, <date>" when no question was asked.
 */
export function askNoteTitle(projectName: string, question: string, date: string): string {
  const words = question.trim().split(/\s+/).filter(Boolean);
  if (words.length === 0) return `${projectName} summary, ${date}`;
  const start = words
    .slice(0, 8)
    .join(" ")
    .replace(/[?.!,;:]+$/, "");
  return `${projectName}: ${start}${words.length > 8 ? "…" : ""}`;
}
