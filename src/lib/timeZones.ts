import { useEffect, useState } from "react";
import { api } from "../services/api";

/** Saved setting for your own time zone. Empty means "this Mac's time zone". */
export const MY_TIME_ZONE_KEY = "timezone.mine";

/** This Mac's time zone, for example America/Los_Angeles. */
export function macTimeZone(): string {
  return Intl.DateTimeFormat().resolvedOptions().timeZone;
}

/** Every time zone name the system knows. */
export function allTimeZones(): string[] {
  const intl = Intl as unknown as { supportedValuesOf?: (key: string) => string[] };
  try {
    return intl.supportedValuesOf?.("timeZone") ?? ["UTC"];
  } catch {
    return ["UTC"];
  }
}

/** How far a zone is from UTC at a moment, in minutes. */
export function offsetMinutes(zone: string, at: Date): number {
  const parts = new Intl.DateTimeFormat("en-US", {
    timeZone: zone,
    hourCycle: "h23",
    year: "numeric",
    month: "2-digit",
    day: "2-digit",
    hour: "2-digit",
    minute: "2-digit",
    second: "2-digit",
  }).formatToParts(at);
  const get = (type: string) => Number(parts.find((p) => p.type === type)?.value);
  const wallClockAsUtc = Date.UTC(
    get("year"),
    get("month") - 1,
    get("day"),
    get("hour"),
    get("minute"),
    get("second"),
  );
  const instant = at.getTime() - at.getMilliseconds();
  return Math.round((wallClockAsUtc - instant) / 60000);
}

/** The clock time in a zone, for example "9:40 AM". */
export function clockIn(zone: string, at: Date): string {
  return new Intl.DateTimeFormat(undefined, {
    timeZone: zone,
    hour: "numeric",
    minute: "2-digit",
  }).format(at);
}

/** "3 hours ahead of you", "5.5 hours behind you", or "same time as you". */
export function describeDifference(theirs: string, mine: string, at: Date = new Date()): string {
  const diff = offsetMinutes(theirs, at) - offsetMinutes(mine, at);
  if (diff === 0) return "same time as you";
  const hours = Math.abs(diff) / 60;
  const amount = Number.isInteger(hours) ? String(hours) : hours.toFixed(1);
  const unit = hours === 1 ? "hour" : "hours";
  return `${amount} ${unit} ${diff > 0 ? "ahead of" : "behind"} you`;
}

/** Your time zone: the saved one, or this Mac's. */
export function useMyTimeZone(): string {
  const [zone, setZone] = useState(macTimeZone());
  useEffect(() => {
    api
      .getSetting(MY_TIME_ZONE_KEY)
      .then((value) => {
        if (value) setZone(value);
      })
      .catch(() => undefined);
  }, []);
  return zone;
}

/** "UTC+5:30", "UTC-6", or "UTC". */
export function formatOffset(minutes: number): string {
  if (minutes === 0) return "UTC";
  const sign = minutes > 0 ? "+" : "-";
  const abs = Math.abs(minutes);
  const h = Math.floor(abs / 60);
  const m = abs % 60;
  return `UTC${sign}${h}${m ? `:${String(m).padStart(2, "0")}` : ""}`;
}

/** Common abbreviations the system does not always give, mapped to their zones. */
const ABBREVIATIONS: Record<string, string[]> = {
  "America/New_York": ["ET", "EST", "EDT", "Eastern"],
  "America/Chicago": ["CT", "CST", "CDT", "Central"],
  "America/Denver": ["MT", "MST", "MDT", "Mountain"],
  "America/Phoenix": ["MST", "Arizona"],
  "America/Los_Angeles": ["PT", "PST", "PDT", "Pacific"],
  "America/Anchorage": ["AKST", "AKDT", "Alaska"],
  "Pacific/Honolulu": ["HST", "Hawaii"],
  "Europe/London": ["GMT", "BST", "UK", "Britain", "England"],
  "Europe/Dublin": ["IST", "Ireland"],
  "Europe/Berlin": ["CET", "CEST", "Germany"],
  "Europe/Paris": ["CET", "CEST", "France"],
  "Asia/Kolkata": ["IST", "India"],
  "Asia/Calcutta": ["IST", "India"],
  "Asia/Singapore": ["SGT"],
  "Asia/Tokyo": ["JST", "Japan"],
  "Asia/Shanghai": ["China", "Beijing"],
  "Australia/Sydney": ["AEST", "AEDT"],
  "Asia/Jerusalem": ["IDT", "Israel"],
  "Asia/Dubai": ["GST", "UAE"],
};

/** The short standard list shown at the top. Alternates cover older zone names. */
const STANDARD_ZONES: string[][] = [
  ["America/New_York"],
  ["America/Chicago"],
  ["America/Denver"],
  ["America/Los_Angeles"],
  ["Europe/London"],
  ["Europe/Berlin"],
  ["Asia/Kolkata", "Asia/Calcutta"],
  ["Asia/Singapore"],
  ["Australia/Sydney"],
];

/** Current city names for zones the system still lists under an old name. */
const CITY_NAMES: Record<string, string> = {
  "Asia/Calcutta": "Kolkata",
  "Asia/Saigon": "Ho Chi Minh",
  "Asia/Katmandu": "Kathmandu",
  "Asia/Rangoon": "Yangon",
  "Europe/Kiev": "Kyiv",
};

export interface ZoneInfo {
  id: string;
  /** "Chicago" or "Ho Chi Minh". */
  city: string;
  /** "Central Time" or "India Standard Time". */
  name: string;
  /** "UTC-6". */
  offset: string;
  /** Lowercase text the search box matches against. */
  search: string;
}

function zoneName(zone: string, at: Date, style: "long" | "short" | "longGeneric"): string {
  try {
    return (
      new Intl.DateTimeFormat("en-US", { timeZone: zone, timeZoneName: style })
        .formatToParts(at)
        .find((p) => p.type === "timeZoneName")?.value ?? ""
    );
  } catch {
    return "";
  }
}

export function zoneInfo(zone: string, at: Date = new Date()): ZoneInfo {
  const parts = zone.split("/");
  const city = CITY_NAMES[zone] ?? parts[parts.length - 1].replace(/_/g, " ");
  const name = zoneName(zone, at, "longGeneric") || zoneName(zone, at, "long");
  let minutes = 0;
  try {
    minutes = offsetMinutes(zone, at);
  } catch {
    // Unknown zone: shown as UTC.
  }
  const offset = formatOffset(minutes);
  const sign = minutes < 0 ? "-" : "+";
  const abs = Math.abs(minutes);
  const hm = `${Math.floor(abs / 60)}:${String(abs % 60).padStart(2, "0")}`;
  const search = [
    zone.replace(/_/g, " "),
    city,
    name,
    zoneName(zone, at, "long"),
    zoneName(zone, at, "short"),
    ...(ABBREVIATIONS[zone] ?? []),
    offset,
    `${sign}${hm}`,
    `${sign}${hm.padStart(5, "0")}`,
  ]
    .join(" | ")
    .toLowerCase();
  return { id: zone, city, name, offset, search };
}

/** True when every word typed appears somewhere in the zone's names or offset. */
export function matchesZone(info: ZoneInfo, query: string): boolean {
  const words = query.toLowerCase().trim().split(/\s+/).filter(Boolean);
  return words.every((w) => {
    if (/^[+-]\d/.test(w) && !w.includes(":")) {
      // "+5" means whole hours: match "+5:00" and "+5:30", but not "+15:00".
      return info.search.includes(`| ${w}:`) || info.search.includes(`|${w}:`);
    }
    if (/^[a-z]{1,4}$/.test(w)) {
      // Short words such as "ist" or "ct" match the start of a word, so "ct" does not hit "Pacific".
      return new RegExp(`(^|[^a-z])${w}`).test(info.search);
    }
    return info.search.includes(w);
  });
}

function escapeRegExp(text: string): string {
  return text.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
}

/** Matching zones, best first: whole-word matches (such as "India" or "IST") before partial ones. */
export function searchZones(infos: ZoneInfo[], query: string): ZoneInfo[] {
  const words = query.toLowerCase().trim().split(/\s+/).filter(Boolean);
  const score = (info: ZoneInfo) =>
    words.reduce((sum, w) => {
      const whole = new RegExp(`(^|[^a-z0-9])${escapeRegExp(w)}($|[^a-z0-9])`).test(info.search);
      return sum + (whole ? 2 : 0) + (info.city.toLowerCase().startsWith(w) ? 1 : 0);
    }, 0);
  return infos
    .filter((info) => matchesZone(info, query))
    .map((info, i) => ({ info, i, s: score(info) }))
    .sort((a, b) => b.s - a.s || a.i - b.i)
    .map((x) => x.info);
}

/** Zones for the top of the picker: people's zones, your own, then the standard list. */
export function commonZones(used: string[], mine: string, all: string[]): string[] {
  const known = new Set(all);
  const standard = STANDARD_ZONES.map((alts) => alts.find((z) => known.has(z)) ?? alts[0]);
  const out: string[] = [];
  for (const z of [...used, mine, ...standard]) {
    if (z && !out.includes(z)) out.push(z);
  }
  return out;
}
