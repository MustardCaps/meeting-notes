import { useEffect, useState } from "react";
import { Link } from "react-router";
import { api } from "../services/api";
import { BulkBar, SelectAllRow } from "../components/BulkSelect";
import { EditIconButton } from "../components/EditIconButton";
import { confirmBulk, runEach, useSelection } from "../lib/bulk";
import { normalizeTag } from "../lib/tags";
import type { TagCount } from "../types/tags";
import { DeleteIconButton } from "../components/DeleteIconButton";
import { confirmAction } from "../services/dialogs";

/** Every tag in use. Rename a tag here, or delete it from every item that carries it. */
export function TagsPage() {
  const [tags, setTags] = useState<TagCount[]>([]);
  const [editing, setEditing] = useState<string | null>(null);
  const [draft, setDraft] = useState("");
  const [newTag, setNewTag] = useState("");
  const [error, setError] = useState<string | null>(null);

  const reload = () =>
    api
      .listTags()
      .then(setTags)
      .catch((e: unknown) => setError(String(e)));

  useEffect(() => {
    void reload();
  }, []);

  const sel = useSelection(tags.map((t) => t.name));
  const bulkDelete = async () => {
    const names = sel.selected;
    if (!(await confirmBulk(names.length, "tag", "Delete"))) return;
    setError(null);
    const { done: removed, error: failed } = await runEach(names, (name) => api.deleteTag(name));
    sel.clear();
    await reload();
    if (failed) setError(`Deleted ${removed} of ${names.length}. ${failed}`);
  };

  const run = async (action: () => Promise<void>) => {
    setError(null);
    try {
      await action();
      await reload();
    } catch (e) {
      setError(String(e));
    }
  };

  const addTag = (e: React.FormEvent) => {
    e.preventDefault();
    const name = normalizeTag(newTag);
    if (!name) {
      setError("Type a tag name first.");
      return;
    }
    setNewTag("");
    void run(() => api.createTag(name));
  };

  const saveRename = (old: string) => {
    const next = normalizeTag(draft);
    if (!next) {
      setError("Type a tag name first.");
      return;
    }
    setEditing(null);
    void run(() => api.renameTag(old, next));
  };

  return (
    <div className="flex w-full flex-col gap-6 p-6">
      <div className="flex flex-col gap-1">
        <h1 className="text-lg font-semibold text-slate-900">Tags</h1>
        <p className="text-sm text-slate-500">
          Rename a tag, or delete it from everything that carries it. Renaming to a tag that already
          exists joins the two.
        </p>
      </div>

      <form onSubmit={addTag} className="flex flex-wrap items-center gap-2">
        <input
          value={newTag}
          onChange={(e) => setNewTag(e.target.value)}
          placeholder="New tag name"
          aria-label="New tag name"
          className="min-w-48 flex-1 rounded-md border border-slate-300 px-2 py-1.5 text-sm"
        />
        <button
          type="submit"
          disabled={!newTag.trim()}
          className="rounded-md bg-accent px-3 py-1.5 text-sm font-medium text-on-accent disabled:opacity-40"
        >
          Add tag
        </button>
      </form>

      {error && <p className="text-sm text-red-600">{error}</p>}

      <BulkBar
        count={sel.selected.length}
        noun="tag"
        onClear={sel.clear}
        actions={<DeleteIconButton onClick={() => void bulkDelete()} variant="dark" />}
      />
      <div className="rounded-md border border-slate-200">
        <SelectAllRow checked={sel.allChecked} count={tags.length} onToggle={sel.toggleAll} />
        <ul className="divide-y divide-slate-200">
          {tags.map((t, i) => (
            <li
              key={t.name}
              className={`flex flex-wrap items-center gap-3 px-3 py-2 text-sm ${i % 2 === 1 ? "bg-slate-50" : ""}`}
            >
              <input
                type="checkbox"
                checked={sel.isSelected(t.name)}
                onChange={() => sel.toggle(t.name)}
                aria-label={`Select #${t.name}`}
              />
              {editing === t.name ? (
                <form
                  className="flex flex-1 flex-wrap items-center gap-2"
                  onSubmit={(e) => {
                    e.preventDefault();
                    saveRename(t.name);
                  }}
                >
                  <input
                    autoFocus
                    value={draft}
                    onChange={(e) => setDraft(e.target.value)}
                    onKeyDown={(e) => {
                      if (e.key === "Escape") setEditing(null);
                    }}
                    aria-label={`New name for ${t.name}`}
                    className="min-w-40 flex-1 rounded-md border border-slate-300 px-2 py-1 text-sm"
                  />
                  <button
                    type="submit"
                    className="rounded-md bg-accent px-3 py-1 font-medium text-on-accent"
                  >
                    Save
                  </button>
                  <button
                    type="button"
                    onClick={() => setEditing(null)}
                    className="rounded-md px-2 py-1 text-slate-600 hover:text-slate-900"
                  >
                    Cancel
                  </button>
                </form>
              ) : (
                <>
                  <Link
                    to={`/tags/${encodeURIComponent(t.name)}`}
                    className="flex-1 hover:underline"
                  >
                    #{t.name}
                  </Link>
                  <span className="text-xs text-slate-500">
                    {t.count} {t.count === 1 ? "item" : "items"}
                  </span>
                  <EditIconButton
                    label={`Rename #${t.name}`}
                    onClick={() => {
                      setDraft(t.name);
                      setEditing(t.name);
                    }}
                  />
                  <DeleteIconButton
                    onClick={async () => {
                      const ok = await confirmAction(
                        `Delete the tag #${t.name}?`,
                        `It is removed from ${t.count} ${t.count === 1 ? "item" : "items"}. The items stay.`,
                      );
                      if (ok) void run(() => api.deleteTag(t.name));
                    }}
                  />
                </>
              )}
            </li>
          ))}
          {tags.length === 0 && (
            <li className="px-3 py-2 text-sm text-slate-400">
              No tags yet. Add tags on a meeting, note, person, or task.
            </li>
          )}
        </ul>
      </div>
    </div>
  );
}
