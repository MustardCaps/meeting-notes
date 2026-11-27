export interface RelatedItem {
  /** `meeting`, `note`, `person`, `task` or `tag`. */
  kind: string;
  id: string;
  title: string;
  detail: string | null;
  /** An ISO timestamp, shown as a date, when there is one. */
  when: string | null;
}

export interface RelatedSection {
  title: string;
  items: RelatedItem[];
}
