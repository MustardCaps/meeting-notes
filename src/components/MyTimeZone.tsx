import { useEffect, useState } from "react";
import { api } from "../services/api";
import { MY_TIME_ZONE_KEY, macTimeZone } from "../lib/timeZones";
import { TimeZonePicker } from "./TimeZonePicker";

/** Your own time zone, used to show how far away people are. Empty means this Mac's zone. */
export function MyTimeZone() {
  const [zone, setZone] = useState("");
  const [error, setError] = useState<string | null>(null);
  const [usedZones, setUsedZones] = useState<string[]>([]);

  useEffect(() => {
    api
      .getSetting(MY_TIME_ZONE_KEY)
      .then((value) => setZone(value ?? ""))
      .catch(() => undefined);
    api
      .listPeople()
      .then((people) =>
        setUsedZones([...new Set(people.map((p) => p.timeZone).filter((z): z is string => !!z))]),
      )
      .catch(() => undefined);
  }, []);

  const change = async (next: string) => {
    setZone(next);
    setError(null);
    try {
      await api.setSetting(MY_TIME_ZONE_KEY, next);
    } catch (e) {
      setError(String(e));
    }
  };

  return (
    <section className="flex flex-col gap-2">
      <h2 className="text-base font-semibold text-slate-900">My time zone</h2>
      <div className="flex flex-col gap-1 text-sm text-slate-700">
        <span>Used to show how far ahead or behind people are on their person page.</span>
        <TimeZonePicker
          value={zone}
          onChange={(next) => void change(next)}
          emptyLabel={`This Mac (${macTimeZone().replace(/_/g, " ")})`}
          usedZones={usedZones}
          myZone={macTimeZone()}
          ariaLabel="My time zone"
          className="max-w-96"
        />
      </div>
      {error && <p className="text-sm text-red-600">{error}</p>}
    </section>
  );
}
