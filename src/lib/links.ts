/** The page for one item, by kind and id. Tags use their name as the id. */
export function pathFor(kind: string, id: string): string {
  switch (kind) {
    case "note":
      return `/notes/${id}`;
    case "meeting":
      return `/meetings/${id}`;
    case "person":
      return `/people/${id}`;
    case "task":
      return `/tasks/${id}`;
    case "tag":
      return `/tags/${encodeURIComponent(id)}`;
    default:
      return "/";
  }
}
