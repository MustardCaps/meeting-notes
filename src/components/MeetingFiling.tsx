import { useEffect, useState } from "react";
import { api } from "../services/api";
import { useAppStore } from "../store/appStore";
import type { Meeting } from "../types/meeting";
import type { Project } from "../types/projects";

/** Where a meeting is filed: its project, and whether it is archived. */
export function MeetingFiling({ meeting }: { meeting: Meeting }) {
  const refresh = useAppStore((s) => s.refresh);
  const [projects, setProjects] = useState<Project[]>([]);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    api
      .listProjects()
      .then(setProjects)
      .catch((e: unknown) => setError(String(e)));
  }, []);

  const run = async (action: () => Promise<unknown>) => {
    setBusy(true);
    setError(null);
    try {
      await action();
      await refresh();
    } catch (e) {
      setError(String(e));
    } finally {
      setBusy(false);
    }
  };

  return (
    <section className="flex flex-wrap items-center gap-3 text-sm">
      <label className="flex items-center gap-2">
        <span className="text-slate-600">Project</span>
        <select
          aria-label="Project"
          value={meeting.projectId ?? ""}
          disabled={busy}
          onChange={(e) =>
            void run(() => api.setMeetingProject(meeting.id, e.target.value || null))
          }
          className="max-w-64 rounded-md border border-slate-300 px-2 py-1"
        >
          <option value="">No project</option>
          {projects.map((p) => (
            <option key={p.id} value={p.id}>
              {p.name}
            </option>
          ))}
        </select>
      </label>
      {error && <p className="w-full text-sm text-red-600">{error}</p>}
    </section>
  );
}
