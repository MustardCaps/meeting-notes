import { describe, expect, it } from "vitest";
import { matchPerson, normalizeName } from "./people";
import type { Person } from "../types/people";

const base = {
  email: null,
  title: null,
  department: null,
  location: null,
  timeZone: null,
  managerId: null,
  createdAt: "",
  updatedAt: "",
};
const people: Person[] = [
  { ...base, id: "1", name: "Priya Shah" },
  { ...base, id: "2", name: "Jane Doe" },
];

describe("matchPerson", () => {
  it("matches Teams-style 'Last, First' to a person", () => {
    expect(normalizeName("Shah, Priya")).toBe("priya shah");
    expect(matchPerson("Shah, Priya", people)?.id).toBe("1");
    expect(matchPerson("  jane   doe ", people)?.id).toBe("2");
  });

  it("returns undefined for someone not in People", () => {
    expect(matchPerson("Sam Rivera", people)).toBeUndefined();
    expect(matchPerson("", people)).toBeUndefined();
  });
});
