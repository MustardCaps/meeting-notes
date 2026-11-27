import type { Person } from "../types/people";

/** "Rivera, Sam" and "Sam Rivera" both become "sam rivera". */
export function normalizeName(name: string): string {
  const n = name.trim().toLowerCase().replace(/\s+/g, " ");
  const comma = n.match(/^([^,]+),\s*(.+)$/);
  return comma ? `${comma[2]} ${comma[1]}` : n;
}

/** The person whose name matches an owner written in a transcript, or undefined. */
export function matchPerson(owner: string, people: Person[]): Person | undefined {
  const key = normalizeName(owner);
  if (!key) return undefined;
  return people.find((p) => normalizeName(p.name) === key);
}
