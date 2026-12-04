import { useEffect, useState } from "react";
import { Link, useNavigate, useParams } from "react-router";
import { DetailLayout } from "../components/DetailLayout";
import { RelatedPanel } from "../components/RelatedPanel";
import { EditIconButton } from "../components/EditIconButton";
import { Markdown } from "../components/Markdown";
import { api } from "../services/api";
import { pathFor } from "../lib/links";
import { normalizeTag } from "../lib/tags";
import { formatDateTime } from "../lib/format";
import type { TagCount, TaggedItem } from "../types/tags";
import { DeleteIconButton } from "../components/DeleteIconButton";
import { confirmAction } from "../services/dialogs";

const groups: { kind: string; label: string; one: string }[] = [
  { kind: "meeting", label: "meetings", one: "meeting" },
  { kind: "note", label: "notes", one: "note" },
  { kind: "person", label: "people", one: "person" },
  { kind: "task", label: "tasks", one: "task" },
];

export function TagPage() {
  const { name = "" } = useParams();
  const navigate = useNavigate();
  const [items, setItems] = useState<TaggedItem[] | null>(null);
  const [info, setInfo] = useState<TagCount | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [editing, setEditing] = useState(false);
  const [draft, setDraft] = useState("");
  const [editingDesc, setEditingDesc] = useState(false);
  const [descDraft, setDescDraft] = useState("");

  const loadInfo = () =>
    api
      .listTags()
      .then((all) => setInfo(all.find((t) => t.name.toLowerCase() === name.toLowerCase()) ?? null))
      .catch((e: unknown) => setError(String(e)));

  useEffect(() => {
    api
      .itemsWithTag(name)
      .then(setItems)
      .catch((e: unknown) => setError(String(e)));
    void loadInfo();
    // loadInfo depends on the tag name only.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [name]);

  const saveDescription = async () => {
    setError(null);
    try {
      await api.setTagDescription(name, descDraft);
      setEditingDesc(false);
      await loadInfo();
    } catch (e) {
      setError(String(e));
    }
  };

  const saveAutoAdd = async (on: boolean) => {
    setError(null);
    try {
      await api.setTagAutoAdd(name, on);
      await loadInfo();
    } catch (e) {
      setError(String(e));
    }
  };

  // "2 meetings · 1 task", from the items themselves.
  const breakdown = items
    ? groups
        .map((g) => {
          const n = items.filter((i) => i.kind === g.kind).length;
          return n === 0 ? null : `${n} ${n === 1 ? g.one : g.label}`;
        })
        .filter(Boolean)
        .join(" · ") || "Nothing has this tag yet."
    : null;

  const saveRename = async () => {
    const next = normalizeTag(draft);
    if (!next) {
      setError("Type a tag name first.");
      return;
    }
    setError(null);
    try {
      await api.renameTag(name, next);
      setEditing(false);
      // A rename can join two tags, so go to the name the tag now has.
      navigate(`/tags/${encodeURIComponent(next)}`, { replace: true });
    } catch (e) {
      setError(String(e));
    }
  };

  const remove = async () => {
    const count = items?.length ?? 0;
    const what = count === 1 ? "item" : "items";
    const ok = await confirmAction(
      `Delete the tag #${name}?`,
      `It is removed from ${count} ${what}. The items stay.`,
    );
    if (!ok) return;
    setError(null);
    try {
      await api.deleteTag(name);
      navigate("/tags", { replace: true });
    } catch (e) {
      setError(String(e));
    }
  };

  return (
    <DetailLayout
      related={<RelatedPanel key={name} kind="tag" id={name} />}
      crumbs={[{ label: "Tags", to: "/tags" }, { label: `#${name}` }]}
    >
      <div className="flex flex-col gap-2">
        <div className="flex flex-wrap items-center justify-between gap-3">
          {editing ? (
            <form
              className="flex flex-1 flex-wrap items-center gap-2"
              onSubmit={(e) => {
                e.preventDefault();
                void saveRename();
              }}
            >
              <input
                autoFocus
                value={draft}
                onChange={(e) => setDraft(e.target.value)}
                onKeyDown={(e) => {
                  if (e.key === "Escape") setEditing(false);
                }}
                aria-label="New tag name"
                className="min-w-48 flex-1 rounded-md border border-slate-300 px-2 py-1 text-base"
              />
              <button
                type="submit"
                className="rounded-md bg-accent px-3 py-1 text-sm font-medium text-on-accent"
              >
                Save
              </button>
              <button
                type="button"
                onClick={() => setEditing(false)}
                className="rounded-md px-2 py-1 text-sm text-slate-600 hover:text-slate-900"
              >
                Cancel
              </button>
            </form>
          ) : (
            <>
              <h1 className="text-xl font-semibold text-slate-900">#{name}</h1>
              <div className="flex gap-4 text-sm">
                <EditIconButton
                  label="Rename tag"
                  onClick={() => {
                    setDraft(name);
                    setError(null);
                    setEditing(true);
                  }}
                />
                <DeleteIconButton onClick={() => void remove()} />
              </div>
            </>
          )}
        </div>
        {breakdown && <p className="text-sm text-slate-500">{breakdown}</p>}
        {info && <p className="text-xs text-slate-400">Created {formatDateTime(info.createdAt)}</p>}
      </div>

      <section className="flex flex-col gap-2">
        {editingDesc ? (
          <form
            className="flex flex-col gap-2"
            onSubmit={(e) => {
              e.preventDefault();
              void saveDescription();
            }}
          >
            <textarea
              autoFocus
              value={descDraft}
              onChange={(e) => setDescDraft(e.target.value)}
              aria-label="Description"
              placeholder="What is this tag for?"
              rows={3}
              className="rounded-md border border-slate-300 px-2 py-1.5 text-sm"
            />
            <div className="flex gap-2">
              <button
                type="submit"
                className="rounded-md bg-accent px-3 py-1 text-sm font-medium text-on-accent"
              >
                Save
              </button>
              <button
                type="button"
                onClick={() => setEditingDesc(false)}
                className="rounded-md px-2 py-1 text-sm text-slate-600 hover:text-slate-900"
              >
                Cancel
              </button>
            </div>
          </form>
        ) : (
          <div className="flex items-start justify-between gap-3">
            {info?.description ? (
              <Markdown text={info.description} className="min-w-0 flex-1" />
            ) : (
              <p className="text-sm text-slate-700">No description yet.</p>
            )}
            <EditIconButton
              label="Edit description"
              onClick={() => {
                setDescDraft(info?.description ?? "");
                setEditingDesc(true);
              }}
            />
          </div>
        )}
      </section>

      {info && (
        <label className="flex items-start gap-2 text-sm text-slate-700">
          <input
            type="checkbox"
            checked={info.autoAdd}
            onChange={(e) => void saveAutoAdd(e.target.checked)}
            className="mt-0.5"
          />
          <span>
            <span className="font-medium">Add automatically.</span> Add this tag to a meeting when
            its transcript mentions it.
          </span>
        </label>
      )}

      {error && <p className="text-sm text-red-600">{error}</p>}
      {items === null && !error && <p className="text-sm text-slate-400">Loading…</p>}

      {items &&
        groups.map((g) => {
          const rows = items.filter((i) => i.kind === g.kind);
          if (rows.length === 0) return null;
          return (
            <section key={g.kind} className="flex flex-col gap-2">
              <h2 className="text-sm font-semibold uppercase tracking-wide text-slate-500">
                {g.label}
              </h2>
              <ul className="divide-y divide-slate-200 rounded-md border border-slate-200">
                {rows.map((item) => (
                  <li key={`${item.kind}-${item.id}`} className="even:bg-slate-50">
                    <Link
                      to={pathFor(item.kind, item.id)}
                      className="block truncate px-3 py-2 text-sm text-slate-800 hover:bg-slate-100"
                    >
                      {item.title}
                    </Link>
                  </li>
                ))}
              </ul>
            </section>
          );
        })}
    </DetailLayout>
  );
}
