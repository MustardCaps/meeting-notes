import { useEffect, useState } from "react";
import { api } from "../services/api";
import { AudioModels } from "../components/AudioModels";
import { SystemAudioAccess } from "../components/SystemAudioAccess";
import { SpeakerLabels } from "../components/SpeakerLabels";
import { WorkEnvironmentSetting } from "../components/WorkEnvironmentSetting";
import { MyTimeZone } from "../components/MyTimeZone";
import { AiProviderSetting } from "../components/AiProviderSetting";
import { ThemePicker } from "../components/ThemePicker";
import { JiraSetting } from "../components/JiraSetting";
import { RemindersSetting } from "../components/RemindersSetting";
import { ConnectorSetting } from "../components/ConnectorSetting";
import type { DataPaths } from "../types/app";

export function SettingsPage() {
  const [paths, setPaths] = useState<DataPaths | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    api
      .getDataPaths()
      .then(setPaths)
      .catch((e: unknown) => setError(String(e)));
  }, []);

  const labels: Record<string, string> = {
    root: "App folder",
    db: "Database file",
    audio: "Recordings",
    attachments: "Pasted images and files",
    models: "Whisper models",
    temp: "Temporary files",
  };

  return (
    <div className="mx-auto flex w-full max-w-3xl flex-col gap-6 p-6">
      <h1 className="text-xl font-semibold text-slate-900">Settings</h1>

      <div className={card}>
        <ThemePicker />
      </div>

      <div className={card}>
        <div>
          <h2 className="text-base font-semibold text-slate-900">Data location</h2>
          <p className="text-sm text-slate-500">Everything the app saves, on this Mac.</p>
        </div>
        {error && <p className="text-sm text-red-600">{error}</p>}
        {paths ? (
          <dl className="grid grid-cols-1 gap-x-4 gap-y-3 text-sm sm:grid-cols-[10rem_1fr]">
            {(["root", "db", "audio", "attachments", "models", "temp"] as const).map((key) => (
              <div key={key} className="contents">
                <dt className="text-slate-600">{labels[key]}</dt>
                <dd className="break-all rounded bg-slate-50 px-2 py-1 font-mono text-xs text-slate-800">
                  {paths[key]}
                </dd>
              </div>
            ))}
          </dl>
        ) : (
          !error && <p className="text-sm text-slate-400">Loading…</p>
        )}
      </div>

      <div className={card}>
        <div>
          <h2 className="text-base font-semibold text-slate-900">Backup</h2>
          <p className="text-sm text-slate-500">
            Back up while the app is running. Do not copy the database file directly.
          </p>
        </div>
        <pre className="overflow-x-auto rounded-md bg-slate-100 p-3 text-xs text-slate-800">
          {paths ? `sqlite3 "${paths.db}" ".backup backup.db"` : "…"}
        </pre>
      </div>

      <div className={card}>
        <SystemAudioAccess />
      </div>
      <div className={card}>
        <AudioModels />
      </div>
      <div className={card}>
        <SpeakerLabels />
        <MyTimeZone />
        <WorkEnvironmentSetting />
      </div>
      <div className={card}>
        <AiProviderSetting />
      </div>
      <div className={card}>
        <JiraSetting />
        <RemindersSetting />
      </div>
      <div className={card}>
        <ConnectorSetting />
      </div>
    </div>
  );
}

const card = "flex flex-col gap-3 rounded-lg border border-slate-200 bg-white p-4";
