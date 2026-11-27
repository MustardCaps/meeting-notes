// Mirrors src-tauri/src/storage/search.rs `SearchHit`.
export interface SearchHit {
  kind: "note" | "meeting";
  id: string;
  title: string;
  /** Text with \u0001 and \u0002 around matched words (see components/GlobalSearch.tsx). */
  snippet: string;
}
