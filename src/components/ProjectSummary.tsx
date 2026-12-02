import { useEffect, useState } from "react";
import { Link } from "react-router";
import { api } from "../services/api";
import { useAppStore } from "../store/appStore";
import { markdownToHtml } from "../editor/markdownPaste";
import { askNoteTitle } from "../lib/askTitle";
import { accountText, outOfTokens, sentTo, type AiProvider } from "../lib/ai";
import { ClearIconButton } from "./ClearIconButton";
import { CopyIconButton } from "./CopyIconButton";
import { SaveIconButton } from "./SaveIconButton";
import { Markdown } from "./Markdown";
import { SwitchProvider } from "./SwitchProvider";
import type { AiAccount, ProjectSummaryPreview } from "../types/summary";

const fieldClass =
  "w-full rounded-md border border-slate-300 bg-white px-2 py-1 text-sm text-slate-900";

function today(): string {
  const d = new Date();
  const pad = (n: number) => String(n).padStart(2, "0");
  return `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}`;
}

/**
 * Ask about a project with the AI provider from Settings. First a review: an optional question,
 * the signed-in account, and exactly what will be sent. Sends only on Continue. The result can be
 * copied, or saved as a new project note when the user clicks save.
 */
export function ProjectSummary({
  projectId,
  projectName,
  onClose,
}: {
  projectId: string;
  projectName: string;
  onClose: () => void;
}) {
  const refresh = useAppStore((s) => s.refresh);
  const saveNote = useAppStore((s) => s.saveNote);
  const [instructions, setInstructions] = useState("");
  // null until the first preview says whether transcripts are short enough to include.
  const [withTranscripts, setWithTranscripts] = useState<boolean | null>(null);
  const [preview, setPreview] = useState<ProjectSummaryPreview | null>(null);
  const [account, setAccount] = useState<AiAccount | null>(null);
  const [stage, setStage] = useState<"review" | "working" | "done">("review");
  const [switchFrom, setSwitchFrom] = useState<AiProvider | null>(null);
  const [summary, setSummary] = useState("");
  const [askedQuestion, setAskedQuestion] = useState("");
  const [savedNoteId, setSavedNoteId] = useState<string | null>(null);
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const loadAccount = () =>
    api
      .aiAccount()
      .then(setAccount)
      .catch((e: unknown) => setError(String(e)));

  useEffect(() => {
    void loadAccount();
  }, []);

  useEffect(() => {
    let cancelled = false;
    api
      .previewProjectSummary(projectId, withTranscripts ?? false)
      .then((p) => {
        if (cancelled) return;
        if (withTranscripts === null) {
          // Short transcripts are included by default; long ones only when ticked.
          setWithTranscripts(p.transcriptChars > 0 && p.transcriptsShort);
          if (p.transcriptChars > 0 && p.transcriptsShort) return;
        }
        setPreview(p);
      })
      .catch((e: unknown) => !cancelled && setError(String(e)));
    return () => {
      cancelled = true;
    };
  }, [projectId, withTranscripts]);

  const write = async () => {
    setStage("working");
    setError(null);
    setSwitchFrom(null);
    try {
      setSummary(await api.summarizeProject(projectId, instructions, withTranscripts ?? false));
      setAskedQuestion(instructions);
      setSavedNoteId(null);
      setStage("done");
    } catch (e) {
      const from = outOfTokens(e);
      if (from) setSwitchFrom(from);
      else setError(String(e));
      setStage("review");
    }
  };

  const saveAsNote = async () => {
    setSaving(true);
    setError(null);
    try {
      const created = await api.createProjectNote(projectId);
      await saveNote(created.id, {
        meetingId: null,
        title: askNoteTitle(projectName, askedQuestion, today()),
        contentHtml: markdownToHtml(summary),
      });
      await refresh();
      setSavedNoteId(created.id);
    } catch (e) {
      setError(String(e));
    } finally {
      setSaving(false);
    }
  };

  const tooLong = preview !== null && preview.chars > preview.maxChars;

  return (
    <section className="flex flex-col gap-3 rounded-lg border border-slate-200 bg-white p-4 text-sm">
      <div className="flex items-center justify-between gap-3">
        <h2 className="text-sm font-semibold uppercase tracking-wide text-slate-500">
          Ask about this project
        </h2>
        <div className="flex items-center gap-1">
          {stage === "done" && (
            <>
              <CopyIconButton label="Copy answer" text={summary} />
              <SaveIconButton
                type="button"
                label={savedNoteId ? "Saved as a note" : "Save as a project note"}
                disabled={saving || savedNoteId !== null}
                onClick={() => void saveAsNote()}
              />
            </>
          )}
          <ClearIconButton label="Close" onClick={onClose} />
        </div>
      </div>

      {error && <p className="text-red-600">{error}</p>}

      {stage === "review" && switchFrom && (
        <SwitchProvider
          from={switchFrom}
          onSwitched={() => {
            void loadAccount();
            void write();
          }}
          onCancel={() => setSwitchFrom(null)}
        />
      )}

      {stage === "review" && !switchFrom && (
        <div className="flex flex-col gap-3">
          <label className="flex flex-col gap-0.5">
            <span className="text-slate-500">Your question</span>
            <textarea
              value={instructions}
              onChange={(e) => setInstructions(e.target.value)}
              rows={2}
              placeholder="e.g. What did we decide about releases? Leave empty for a summary."
              aria-label="Your question"
              className={fieldClass}
            />
          </label>

          {preview !== null && preview.transcriptChars > 0 && (
            <label className="flex items-center gap-2">
              <input
                type="checkbox"
                checked={withTranscripts ?? false}
                onChange={(e) => setWithTranscripts(e.target.checked)}
              />
              <span className="text-slate-700">
                Include transcripts ({preview.transcriptChars.toLocaleString()} characters)
              </span>
            </label>
          )}

          <div className="flex flex-col gap-1">
            <span className="text-slate-500">
              What will be sent
              {preview && ` (${preview.chars.toLocaleString()} characters)`}
            </span>
            <span className="text-xs text-slate-500">
              A meeting with a saved summary sends that summary and its tasks, not its notes or
              transcript.
            </span>
            <pre className="max-h-64 overflow-auto whitespace-pre-wrap rounded-md border border-slate-200 bg-slate-50 p-2 font-sans text-xs text-slate-700">
              {preview ? preview.text : "Loading…"}
            </pre>
            {tooLong && (
              <p className="text-red-600">
                This is too long to send at once. Untick Include transcripts, or move some meetings
                out of the project.
              </p>
            )}
          </div>

          {account && (
            <div className="flex flex-col gap-1">
              <p className="font-medium text-slate-700">{accountText(account)}</p>
              <p className="text-slate-700">
                Continue sends your question and the text above to {sentTo[account.provider]}.
                Nothing else is sent, and nothing is saved.
              </p>
            </div>
          )}

          <button
            type="button"
            onClick={() => void write()}
            disabled={!account || !preview || tooLong}
            className="w-fit rounded-md bg-accent px-2.5 py-1 font-medium text-on-accent disabled:opacity-40"
          >
            Continue
          </button>
        </div>
      )}

      {stage === "working" && <p className="text-slate-500">Working on it…</p>}

      {stage === "done" && (
        <div className="flex flex-col gap-2">
          {savedNoteId && (
            <p className="text-slate-600">
              Saved as a project note.{" "}
              <Link to={`/notes/${savedNoteId}`} className="underline underline-offset-2">
                Open it
              </Link>
            </p>
          )}
          <Markdown text={summary} />
          <button
            type="button"
            onClick={() => setStage("review")}
            className="w-fit text-slate-600 underline underline-offset-2 hover:text-slate-900"
          >
            Change your question and ask again
          </button>
        </div>
      )}
    </section>
  );
}
