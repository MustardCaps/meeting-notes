import { useState } from "react";
import type { Person, PersonInput } from "../types/people";
import { useMyTimeZone } from "../lib/timeZones";
import { ClearIconButton } from "./ClearIconButton";
import { DeleteIconButton } from "./DeleteIconButton";
import { SaveIconButton } from "./SaveIconButton";
import { TimeZonePicker } from "./TimeZonePicker";

const fieldClass = "rounded-md border border-slate-300 px-2 py-1.5 text-sm";

/** The fields of a person. Used on the profile page for both new and existing people. */
export function PersonForm({
  initial,
  isNew,
  managers,
  onSave,
  onCancel,
  onDelete,
}: {
  initial: PersonInput;
  isNew: boolean;
  /** People who can be picked as this person's manager (never the person themselves). */
  managers: Person[];
  onSave: (input: PersonInput) => Promise<void>;
  onCancel: () => void;
  onDelete?: () => Promise<void>;
}) {
  const [form, setForm] = useState<PersonInput>(initial);
  const [error, setError] = useState<string | null>(null);
  const [saving, setSaving] = useState(false);
  const myZone = useMyTimeZone();
  const usedZones = [...new Set(managers.map((m) => m.timeZone).filter((z): z is string => !!z))];

  const set = <K extends keyof PersonInput>(key: K, value: PersonInput[K]) =>
    setForm((f) => ({ ...f, [key]: value }));

  const submit = async () => {
    setError(null);
    setSaving(true);
    try {
      await onSave(form);
    } catch (e) {
      setError(String(e));
    } finally {
      setSaving(false);
    }
  };

  return (
    <form
      className="flex flex-col gap-3"
      onSubmit={(e) => {
        e.preventDefault();
        void submit();
      }}
    >
      <div className="flex items-center justify-between gap-4">
        <h1 className="text-xl font-semibold text-slate-900">
          {isNew ? "New person" : "Edit person"}
        </h1>
        <div className="flex items-center gap-2">
          {onDelete && (
            <DeleteIconButton
              onClick={() => {
                void onDelete();
              }}
            />
          )}
          <ClearIconButton label="Cancel" variant="cancel" onClick={onCancel} />
          <SaveIconButton label={saving ? "Saving…" : "Save"} disabled={saving} />
        </div>
      </div>
      {error && <p className="text-sm text-red-600">{error}</p>}
      <label className="flex flex-col gap-1 text-sm">
        Name
        <input
          required
          value={form.name}
          onChange={(e) => set("name", e.target.value)}
          className={fieldClass}
        />
      </label>
      <label className="flex flex-col gap-1 text-sm">
        Email
        <input
          type="email"
          value={form.email ?? ""}
          onChange={(e) => set("email", e.target.value)}
          className={fieldClass}
        />
      </label>
      <label className="flex flex-col gap-1 text-sm">
        Job title
        <input
          value={form.title ?? ""}
          onChange={(e) => set("title", e.target.value)}
          className={fieldClass}
        />
      </label>
      <label className="flex flex-col gap-1 text-sm">
        Department
        <input
          value={form.department ?? ""}
          onChange={(e) => set("department", e.target.value)}
          className={fieldClass}
        />
      </label>
      <div className="flex flex-col gap-1 text-sm">
        Time zone
        <TimeZonePicker
          value={form.timeZone ?? ""}
          onChange={(zone) => set("timeZone", zone || null)}
          emptyLabel="Not set"
          usedZones={usedZones}
          myZone={myZone}
          ariaLabel="Time zone"
        />
      </div>
      <label className="flex flex-col gap-1 text-sm">
        Location
        <input
          value={form.location ?? ""}
          onChange={(e) => set("location", e.target.value)}
          placeholder="For example Austin, TX"
          className={fieldClass}
        />
      </label>
      <label className="flex flex-col gap-1 text-sm">
        Manager
        <select
          value={form.managerId ?? ""}
          onChange={(e) => set("managerId", e.target.value || null)}
          className={fieldClass}
        >
          <option value="">None</option>
          {managers.map((m) => (
            <option key={m.id} value={m.id}>
              {m.name}
            </option>
          ))}
        </select>
      </label>
    </form>
  );
}
