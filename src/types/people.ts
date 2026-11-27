// Mirrors src-tauri/src/storage/people.rs.
export interface Person {
  id: string;
  name: string;
  email: string | null;
  title: string | null;
  department: string | null;
  location: string | null;
  timeZone: string | null;
  managerId: string | null;
  createdAt: string;
  updatedAt: string;
}

export interface PersonInput {
  name: string;
  email: string | null;
  title: string | null;
  department: string | null;
  location: string | null;
  timeZone: string | null;
  managerId: string | null;
}
