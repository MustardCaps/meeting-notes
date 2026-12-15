import { useEffect, useState } from "react";
import { CopyIconButton } from "../components/CopyIconButton";
import { itemReference } from "../lib/itemReference";
import { Link, useNavigate, useParams } from "react-router";
import { DetailLayout } from "../components/DetailLayout";
import { RelatedPanel } from "../components/RelatedPanel";
import { TagEditor } from "../components/TagEditor";
import { EditIconButton } from "../components/EditIconButton";
import { PersonForm } from "../components/PersonForm";
import { api } from "../services/api";
import { clockIn, describeDifference, useMyTimeZone } from "../lib/timeZones";
import type { Person, PersonInput } from "../types/people";
import { confirmAction } from "../services/dialogs";

const emptyInput: PersonInput = {
  name: "",
  email: null,
  title: null,
  department: null,
  location: null,
  timeZone: null,
  managerId: null,
};

function inputFrom(p: Person): PersonInput {
  return {
    name: p.name,
    email: p.email,
    title: p.title,
    department: p.department,
    location: p.location,
    timeZone: p.timeZone,
    managerId: p.managerId,
  };
}

/** One person's profile. `/people/new` is a blank profile; the edit icon edits in place. */
export function PersonPage() {
  const { personId = "" } = useParams();
  const navigate = useNavigate();
  const [people, setPeople] = useState<Person[] | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [editing, setEditing] = useState(false);
  const myZone = useMyTimeZone();

  const reload = () =>
    api
      .listPeople()
      .then(setPeople)
      .catch((e: unknown) => setError(String(e)));

  useEffect(() => {
    void reload();
  }, []);

  if (error) return <p className="p-6 text-sm text-red-600">{error}</p>;
  if (people === null) return <p className="p-6 text-sm text-slate-500">Loading…</p>;

  if (personId === "new") {
    return (
      <DetailLayout
        related={null}
        crumbs={[{ label: "People", to: "/people" }, { label: "New person" }]}
      >
        <PersonForm
          isNew
          initial={emptyInput}
          managers={people}
          onCancel={() => navigate("/people")}
          onSave={async (input) => {
            const created = await api.createPerson(input);
            await reload();
            navigate(`/people/${created.id}`, { replace: true });
          }}
        />
      </DetailLayout>
    );
  }

  const person = people.find((p) => p.id === personId);
  if (!person) return <p className="p-6 text-sm text-slate-500">This person no longer exists.</p>;

  if (editing) {
    return (
      <DetailLayout
        related={null}
        crumbs={[{ label: "People", to: "/people" }, { label: person.name }]}
      >
        <PersonForm
          isNew={false}
          initial={inputFrom(person)}
          managers={people.filter((p) => p.id !== person.id)}
          onCancel={() => setEditing(false)}
          onSave={async (input) => {
            await api.updatePerson(person.id, input);
            await reload();
            setEditing(false);
          }}
          onDelete={async () => {
            const ok = await confirmAction(
              `Delete ${person.name}?`,
              "They will be removed from meetings and notes.",
            );
            if (!ok) return;
            await api.deletePerson(person.id);
            navigate("/people", { replace: true });
          }}
        />
      </DetailLayout>
    );
  }

  const manager = person.managerId ? people.find((p) => p.id === person.managerId) : undefined;
  const role = [person.title, person.department].filter(Boolean).join(" · ");

  return (
    <DetailLayout
      related={<RelatedPanel key={person.id} kind="person" id={person.id} />}
      crumbs={[{ label: "People", to: "/people" }, { label: person.name }]}
    >
      <div className="flex flex-col gap-2">
        <div className="flex items-center justify-between gap-4">
          <div className="flex items-center gap-1">
            <h1 className="text-xl font-semibold text-slate-900">{person.name}</h1>
            <CopyIconButton label="Copy reference for AI" text={itemReference("person", person)} />
          </div>
          <EditIconButton label="Edit person" onClick={() => setEditing(true)} />
        </div>
        <dl className="grid grid-cols-[auto_1fr] gap-x-4 gap-y-1 text-sm">
          <dt className="text-slate-500">Role</dt>
          <dd className="text-slate-800">{role || "Not set"}</dd>
          <dt className="text-slate-500">Location</dt>
          <dd className="text-slate-800">{person.location || "Not set"}</dd>
          <dt className="text-slate-500">Time zone</dt>
          <dd className="text-slate-800">
            {person.timeZone
              ? `${person.timeZone.replace(/_/g, " ")}: ${clockIn(person.timeZone, new Date())} there, ${describeDifference(person.timeZone, myZone)}`
              : "Not set"}
          </dd>
          <dt className="text-slate-500">Email</dt>
          <dd className="text-slate-800">{person.email || "Not set"}</dd>
          <dt className="text-slate-500">Manager</dt>
          <dd className="text-slate-800">
            {manager ? (
              <Link to={`/people/${manager.id}`} className="underline">
                {manager.name}
              </Link>
            ) : (
              "Not set"
            )}
          </dd>
        </dl>
      </div>

      <TagEditor key={`person-tags-${person.id}`} kind="person" id={person.id} />
    </DetailLayout>
  );
}
