import { useState } from "react";
import { api } from "../services/api";
import { confirmReplaceSummary } from "../services/dialogs";
import { useAppStore } from "../store/appStore";
import { outOfTokens, type AiProvider } from "../lib/ai";
import { ClearIconButton } from "./ClearIconButton";
import { CopyIconButton } from "./CopyIconButton";
import { EditIconButton } from "./EditIconButton";
import { SaveIconButton } from "./SaveIconButton";
import { SparkleIcon } from "./SendTasks";
import { Markdown } from "./Markdown";
import { SwitchProvider } from "./SwitchProvider";
import type { Meeting } from "../types/meeting";

const fieldClass =
  "w-full rounded-md border border-slate-300 bg-white px-2 py-1 text-sm text-slate-900";

/**
 * The meeting's saved summary. The sparkle writes it with the AI provider from Settings, using the
 * meeting's details, attendees, notes, tasks, transcript, and the optional instructions. The
 * summary is saved on the meeting and can be edited by hand.
 */
export function MeetingSummary({ meeting }: { meeting: Meeting }) {
  const refresh = useAppStore((s) => s.refresh);
  const [instructions, setInstructions] = useState(meeting.aiInstructions);
  const [editing, setEditing] = useState(false);
  const [draft, setDraft] = useState("");
  const [writing, setWriting] = useState(false);
  const [switchFrom, setSwitchFrom] = useState<AiProvider | null>(null);
  const [error, setError] = useState<string | null>(null);

  const saveInstructions = async () => {
    if (instructions.trim() === meeting.aiInstructions) return;
    await api.setMeetingAiInstructions(meeting.id, instructions);
    await refresh();
  };

  const write = async (askFirst: boolean) => {
    setError(null);
    setSwitchFrom(null);
    if (askFirst && meeting.summary.trim() && !(await confirmReplaceSummary())) return;
    setWriting(true);
    setEditing(false);
    try {
      await saveInstructions();
      await api.writeMeetingSummary(meeting.id);
      await refresh();
    } catch (e) {
      const from = outOfTokens(e);
      if (from) setSwitchFrom(from);
      else setError(String(e));
    } finally {
      setWriting(false);
    }
  };

  const saveEdit = async () => {
    setError(null);
    try {
      await api.setMeetingSummary(meeting.id, draft);
      await refresh();
      setEditing(false);
    } catch (e) {
      setError(String(e));
    }
  };

  const hasSummary = meeting.summary.trim() !== "";

  return (
    <section className="flex flex-col gap-2">
      <div className="flex items-center justify-between">
        <h2 className="text-sm font-semibold uppercase tracking-wide text-slate-500">Summary</h2>
        <div className="flex items-center gap-1">
          {hasSummary && !editing && (
            <>
              <CopyIconButton label="Copy summary" text={meeting.summary} />
              <EditIconButton
                label="Edit summary"
                onClick={() => {
                  setDraft(meeting.summary);
                  setEditing(true);
                }}
              />
            </>
          )}
          <button
            type="button"
            onClick={() => void write(true)}
            disabled={writing}
            aria-label={hasSummary ? "Write a new summary" : "Write summary"}
            title={hasSummary ? "Write a new summary" : "Write summary"}
            className="shrink-0 rounded p-1.5 text-accent hover:bg-slate-200 disabled:opacity-40"
          >
            <SparkleIcon />
          </button>
        </div>
      </div>

      <label className="flex flex-col gap-0.5 text-sm">
        <span className="text-slate-500">Instructions for AI (optional)</span>
        <textarea
          value={instructions}
          onChange={(e) => setInstructions(e.target.value)}
          onBlur={() => void saveInstructions().catch((e: unknown) => setError(String(e)))}
          rows={2}
          placeholder="e.g. Focus on budget decisions. Skip small talk."
          aria-label="Instructions for AI"
          className={fieldClass}
        />
      </label>

      {error && <p className="text-sm text-red-600">{error}</p>}
      {switchFrom && (
        <SwitchProvider
          from={switchFrom}
          onSwitched={() => void write(false)}
          onCancel={() => setSwitchFrom(null)}
        />
      )}
      {writing && (
        <p className="text-sm text-slate-500">Writing the summary. This can take a minute.</p>
      )}

      {editing ? (
        <form
          className="flex flex-col gap-2"
          onSubmit={(e) => {
            e.preventDefault();
            void saveEdit();
          }}
        >
          <textarea
            value={draft}
            onChange={(e) => setDraft(e.target.value)}
            rows={14}
            aria-label="Summary"
            className={`${fieldClass} font-mono`}
          />
          <div className="flex gap-1">
            <SaveIconButton label="Save summary" />
            <ClearIconButton label="Cancel" onClick={() => setEditing(false)} />
          </div>
        </form>
      ) : hasSummary ? (
        <Markdown text={meeting.summary} className="rounded-md border border-slate-200 p-3" />
      ) : (
        !writing && (
          <p className="text-sm text-slate-400">No summary yet. Click the sparkle to write one.</p>
        )
      )}
    </section>
  );
}
