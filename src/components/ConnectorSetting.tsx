import { useEffect, useState } from "react";
import { api } from "../services/api";
import { CopyIconButton } from "./CopyIconButton";
import {
  claudeCodeAddCommand,
  claudeCodeRemoveCommand,
  claudeDesktopConfig,
  codexAddCommand,
  codexRemoveCommand,
  copilotAddCommand,
  copilotRemoveCommand,
  isDevBuild,
} from "../lib/connector";

/** How to let Claude, Copilot, or Codex read this app's data. Nothing is set up from here. */
export function ConnectorSetting() {
  const [exe, setExe] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    api
      .connectorCommand()
      .then(setExe)
      .catch((e: unknown) => setError(String(e)));
  }, []);

  return (
    <section className="flex flex-col gap-3">
      <div>
        <h2 className="text-base font-semibold text-slate-900">
          Claude / Copilot / Codex connector
        </h2>
        <p className="text-sm text-slate-500">
          Lets Claude, Copilot, or Codex look up your meetings, notes, transcripts, tasks, projects,
          people, and tags when you ask them a question. They can read, never change. Off until you
          add it below.
        </p>
        <p className="mt-1 text-sm text-amber-700">
          What they read is sent to that AI service, like anything else you type there.
        </p>
      </div>
      {error && <p className="text-sm text-red-600">{error}</p>}
      {exe && isDevBuild(exe) && (
        <p className="text-sm text-amber-700">
          This is a development build. Install the app with scripts/build-local.sh first, then copy
          from the installed app.
        </p>
      )}
      {exe ? (
        <>
          <Step
            title="Claude Desktop"
            how="Claude menu › Settings › Developer › Edit Config. Paste this into the file (if it already has mcpServers, add only the meeting-notes part), save, then quit and reopen Claude."
            label="Copy Claude Desktop config"
            text={claudeDesktopConfig(exe)}
          />
          <Step
            title="Claude Code"
            how="Paste in Terminal and press Return."
            label="Copy Claude Code command"
            text={claudeCodeAddCommand(exe)}
          />
          <Step
            title="Copilot CLI"
            how="Paste in Terminal and press Return."
            label="Copy Copilot CLI command"
            text={copilotAddCommand(exe)}
          />
          <Step
            title="Codex CLI"
            how="Paste in Terminal and press Return."
            label="Copy Codex CLI command"
            text={codexAddCommand(exe)}
          />
          <div className="flex flex-col gap-1 border-t border-slate-100 pt-3">
            <h3 className="text-sm font-medium text-slate-800">To turn it off</h3>
            <p className="text-xs text-slate-500">
              Claude Desktop: remove the meeting-notes part from the config. Claude Code, Copilot
              CLI, and Codex CLI: paste in Terminal.
            </p>
            <Code label="Copy Claude Code remove command" text={claudeCodeRemoveCommand()} />
            <Code label="Copy Copilot CLI remove command" text={copilotRemoveCommand()} />
            <Code label="Copy Codex CLI remove command" text={codexRemoveCommand()} />
          </div>
        </>
      ) : (
        !error && <p className="text-sm text-slate-400">Loading…</p>
      )}
    </section>
  );
}

function Step({
  title,
  how,
  label,
  text,
}: {
  title: string;
  how: string;
  label: string;
  text: string;
}) {
  return (
    <div className="flex flex-col gap-1">
      <h3 className="text-sm font-medium text-slate-800">{title}</h3>
      <p className="text-xs text-slate-500">{how}</p>
      <Code label={label} text={text} />
    </div>
  );
}

function Code({ label, text }: { label: string; text: string }) {
  return (
    <div className="flex items-start gap-1">
      <pre className="min-w-0 flex-1 rounded-md whitespace-pre-wrap break-all bg-slate-100 p-2 text-xs text-slate-800">
        {text}
      </pre>
      <CopyIconButton label={label} text={text} />
    </div>
  );
}
