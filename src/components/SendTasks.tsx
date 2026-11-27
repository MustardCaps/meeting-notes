import { useEffect, useState } from "react";
import { api } from "../services/api";
import {
  AI_PROVIDER_KEY,
  accountText,
  outOfTokens,
  parseProvider,
  sentTo,
  type AiProvider,
} from "../lib/ai";
import { reviewSentence, targetNames, toSend } from "../lib/send";
import { ClearIconButton } from "./ClearIconButton";
import { SwitchProvider } from "./SwitchProvider";
import type { SendReview, SendTarget } from "../types/send";

function TargetIcon({ target }: { target: SendTarget }) {
  return (
    <svg
      aria-hidden="true"
      width="16"
      height="16"
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.8"
      strokeLinecap="round"
      strokeLinejoin="round"
    >
      {target === "jira" ? (
        // A ticket.
        <>
          <path d="M3 8a2 2 0 0 0 0 4v0a2 2 0 0 0 0 4v2h18v-2a2 2 0 0 1 0-4a2 2 0 0 1 0-4V6H3z" />
          <path d="M9 6v12" strokeDasharray="2 2" />
        </>
      ) : (
        // A checklist.
        <>
          <circle cx="5" cy="6" r="1.5" />
          <circle cx="5" cy="12" r="1.5" />
          <circle cx="5" cy="18" r="1.5" />
          <path d="M10 6h11M10 12h11M10 18h11" />
        </>
      )}
    </svg>
  );
}

/** One icon per place that is turned on. The label ("Send to Jira") shows on hover. */
export function SendIconButtons({
  targets,
  onPick,
  variant = "light",
}: {
  targets: SendTarget[];
  onPick: (target: SendTarget) => void;
  variant?: "light" | "dark";
}) {
  const tone =
    variant === "dark"
      ? "text-bar-fg hover:bg-bar-fg/10"
      : "text-slate-500 hover:bg-slate-200 hover:text-slate-900";
  return (
    <>
      {targets.map((t) => (
        <button
          key={t}
          type="button"
          onClick={() => onPick(t)}
          aria-label={`Send to ${targetNames[t]}`}
          title={`Send to ${targetNames[t]}`}
          className={`shrink-0 rounded p-1.5 ${tone}`}
        >
          <TargetIcon target={t} />
        </button>
      ))}
    </>
  );
}

type Result = { title: string; text: string; ok: boolean };

/** The Jira fields as the user has them in the review. Continue sends exactly these. */
type Edit = {
  title: string;
  notes: string;
  instructions: string;
  questions: string[];
  drafting: boolean;
  error: string | null;
};

const fieldClass =
  "w-full rounded-md border border-slate-300 bg-white px-2 py-1 text-sm text-slate-900";

export function SparkleIcon() {
  return (
    <svg
      aria-hidden="true"
      width="16"
      height="16"
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.8"
      strokeLinecap="round"
      strokeLinejoin="round"
    >
      <path d="M12 3l1.8 5.2L19 10l-5.2 1.8L12 17l-1.8-5.2L5 10l5.2-1.8z" />
      <path d="M19 15l.8 2.2L22 18l-2.2.8L19 21l-.8-2.2L16 18l2.2-.8z" />
    </svg>
  );
}

function JiraFields({
  edit,
  provider,
  onChange,
  onDraft,
}: {
  edit: Edit;
  provider: AiProvider;
  onChange: (change: Partial<Edit>) => void;
  onDraft: () => void;
}) {
  return (
    <div className="flex flex-col gap-2">
      {edit.questions.length > 0 && (
        <div className="rounded-md border border-amber-300 bg-amber-50 p-2 text-slate-800">
          <p className="font-medium">Missing information. Add it below before you continue:</p>
          <ul className="list-disc pl-5">
            {edit.questions.map((q, i) => (
              <li key={i}>{q}</li>
            ))}
          </ul>
        </div>
      )}
      <label className="flex flex-col gap-0.5">
        <span className="text-slate-500">Title</span>
        <input
          value={edit.title}
          onChange={(e) => onChange({ title: e.target.value })}
          disabled={edit.drafting}
          className={fieldClass}
        />
      </label>
      <label className="flex flex-col gap-0.5">
        <span className="text-slate-500">Description</span>
        <textarea
          value={edit.notes}
          onChange={(e) => onChange({ notes: e.target.value })}
          disabled={edit.drafting}
          rows={6}
          className={fieldClass}
        />
      </label>
      <div className="flex flex-col gap-0.5">
        <span className="text-slate-500">Instructions (optional)</span>
        <div className="flex items-start gap-2">
          <textarea
            value={edit.instructions}
            onChange={(e) => onChange({ instructions: e.target.value })}
            disabled={edit.drafting}
            rows={2}
            placeholder="For example: add acceptance criteria"
            aria-label="Instructions"
            className={fieldClass}
          />
          <button
            type="button"
            onClick={onDraft}
            disabled={edit.drafting}
            aria-label="Help me write it"
            title="Help me write it"
            className="shrink-0 rounded p-1.5 text-accent hover:bg-slate-200 disabled:opacity-40"
          >
            <SparkleIcon />
          </button>
        </div>
        <p className="text-xs text-slate-500">
          {edit.drafting
            ? "Writing…"
            : `Help me write it sends this task, the fields above, your instructions, and the ` +
              `meeting's notes and transcript to ${sentTo[provider]}. It only fills the fields; ` +
              "nothing is created."}
        </p>
      </div>
      {edit.error && <p className="text-red-600">{edit.error}</p>}
    </div>
  );
}

/**
 * Shows exactly what will be created, and sends only after Continue. For Jira, the title and
 * description can be edited, and the AI can draft a better ticket and list what is missing.
 * Tasks sent to the same place before are listed and skipped. Stops at the first failure.
 */
export function SendReviewPanel({
  taskIds,
  target,
  onClose,
  onSent,
}: {
  taskIds: string[];
  target: SendTarget;
  onClose: () => void;
  onSent: () => void;
}) {
  const [review, setReview] = useState<SendReview | null>(null);
  const [edits, setEdits] = useState<Record<string, Edit>>({});
  const [provider, setProvider] = useState<AiProvider>("claude");
  const [switchFor, setSwitchFor] = useState<{ from: AiProvider; taskId: string } | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [sending, setSending] = useState<string | null>(null);
  const [results, setResults] = useState<Result[] | null>(null);
  const name = targetNames[target];

  useEffect(() => {
    api
      .reviewTaskSend(taskIds, target)
      .then((r) => {
        setReview(r);
        setEdits(
          Object.fromEntries(
            r.items.map((i) => [
              i.taskId,
              {
                title: i.content.title,
                notes: i.content.notes,
                instructions: "",
                questions: [],
                drafting: false,
                error: null,
              },
            ]),
          ),
        );
      })
      .catch((e: unknown) => setError(String(e)));
    if (target === "jira") {
      api
        .getSetting(AI_PROVIDER_KEY)
        .then((v) => setProvider(parseProvider(v)))
        .catch(() => undefined);
    }
    // The ids are fixed while the panel is open.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [target]);

  const change = (taskId: string, c: Partial<Edit>) =>
    setEdits((all) => ({ ...all, [taskId]: { ...all[taskId], ...c } }));

  const draft = async (taskId: string) => {
    const e = edits[taskId];
    setSwitchFor(null);
    change(taskId, { drafting: true, error: null });
    try {
      const d = await api.draftJiraTicket(taskId, e.title, e.notes, e.instructions);
      change(taskId, { title: d.title, notes: d.description, questions: d.questions });
    } catch (err) {
      const from = outOfTokens(err);
      if (from) setSwitchFor({ from, taskId });
      else change(taskId, { error: String(err) });
    } finally {
      change(taskId, { drafting: false });
    }
  };

  const send = async () => {
    if (!review) return;
    const ids = toSend(review);
    const done: Result[] = [];
    setError(null);
    for (const [i, id] of ids.entries()) {
      const title =
        target === "jira"
          ? edits[id].title.trim()
          : (review.items.find((x) => x.taskId === id)?.content.title ?? "");
      setSending(`Sending ${i + 1} of ${ids.length}…`);
      try {
        if (target === "jira") {
          const t = await api.sendTaskToJira(id, title, edits[id].notes);
          done.push({ title, text: `Created ${t.jiraKey ?? ""}`, ok: true });
        } else {
          await api.sendTaskToReminders(id);
          done.push({ title, text: "Added to Reminders", ok: true });
        }
      } catch (e) {
        done.push({ title, text: String(e), ok: false });
        const left = ids.length - i - 1;
        if (left > 0) done.push({ title: "", text: `Stopped. ${left} not sent.`, ok: false });
        break;
      }
    }
    setSending(null);
    setResults(done);
    onSent();
  };

  const ready =
    review !== null &&
    toSend(review).length > 0 &&
    (target !== "jira" ||
      toSend(review).every((id) => edits[id]?.title.trim() && !edits[id].drafting));

  return (
    <section
      aria-label={`Send to ${name}`}
      className="flex flex-col gap-3 rounded-md border border-slate-300 bg-slate-50 p-3 text-sm text-slate-800"
    >
      <div className="flex items-center justify-between gap-2">
        <h2 className="font-semibold text-slate-900">Send to {name}</h2>
        {!sending && <ClearIconButton label="Close" onClick={onClose} />}
      </div>
      {!review && !error && <p className="text-slate-500">Loading…</p>}
      {review && !results && (
        <>
          {review.account && <p className="font-medium">{accountText(review.account)}</p>}
          <p>{reviewSentence(target, review)}</p>
          {switchFor && (
            <SwitchProvider
              from={switchFor.from}
              onSwitched={(to) => {
                setProvider(to);
                void draft(switchFor.taskId);
              }}
              onCancel={() => setSwitchFor(null)}
            />
          )}
          <ul className="flex flex-col gap-2">
            {review.items.map((item) => {
              const edit = edits[item.taskId];
              return (
                <li
                  key={item.taskId}
                  className={`flex flex-col gap-1 rounded-md border border-slate-200 bg-white p-2 ${item.alreadySent ? "opacity-60" : ""}`}
                >
                  {item.alreadySent && (
                    <p className="text-xs font-medium text-slate-500">
                      Already sent ({item.alreadySent}). Skipped.
                    </p>
                  )}
                  {target === "jira" && !item.alreadySent && edit ? (
                    <>
                      <JiraFields
                        edit={edit}
                        provider={provider}
                        onChange={(c) => change(item.taskId, c)}
                        onDraft={() => void draft(item.taskId)}
                      />
                      <p className="text-slate-500">Due: {item.content.due ?? "No due date"}</p>
                    </>
                  ) : (
                    <dl className="grid grid-cols-[auto_1fr] gap-x-3 gap-y-1">
                      <dt className="text-slate-500">Title</dt>
                      <dd>{item.content.title}</dd>
                      <dt className="text-slate-500">
                        {target === "jira" ? "Description" : "Notes"}
                      </dt>
                      <dd className="whitespace-pre-wrap">{item.content.notes || "None"}</dd>
                      <dt className="text-slate-500">Due</dt>
                      <dd>{item.content.due ?? "No due date"}</dd>
                    </dl>
                  )}
                </li>
              );
            })}
          </ul>
          {sending ? (
            <p className="text-slate-500">{sending}</p>
          ) : (
            <div className="flex gap-2">
              <button
                type="button"
                onClick={() => void send()}
                disabled={!ready}
                className="rounded-md bg-accent px-3 py-1 font-medium text-on-accent disabled:opacity-40"
              >
                Continue
              </button>
              <button
                type="button"
                onClick={onClose}
                className="rounded-md px-3 py-1 text-slate-600 hover:text-slate-900"
              >
                Cancel
              </button>
            </div>
          )}
        </>
      )}
      {results && (
        <ul className="flex flex-col gap-1">
          {results.map((r, i) => (
            <li key={i} className={r.ok ? "text-slate-800" : "text-red-600"}>
              {r.title ? `${r.title}: ` : ""}
              {r.text}
            </li>
          ))}
        </ul>
      )}
      {error && <p className="text-red-600">{error}</p>}
    </section>
  );
}
