import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { create } from "zustand";
import { t } from "../../shared/i18n";
import type { Limit, UsageView } from "../../shared/ipc";

export const useUsage = create<{ view: UsageView | null }>(() => ({ view: null }));

let started = false;

/** Subscribes once to the backend's "usage" event; safe to call from every mount. */
export function startUsage() {
  if (started) return;
  started = true;
  let heard = false;
  void listen<UsageView>("usage", (event) => {
    heard = true;
    useUsage.setState({ view: event.payload });
  });
  void invoke<UsageView>("usage_get").then((view) => {
    // An event that arrived while the snapshot was in flight is newer; keep it.
    if (!heard) useUsage.setState({ view });
  });
}

/** A window whose reset time has passed: what was reported no longer holds. */
export function isStale(limit: Limit, now: number) {
  return limit.resetsAt !== null && limit.resetsAt * 1000 <= now;
}

/** The fullest limit of the focused agent, else of any provider; never a stale one. */
export function headline(view: UsageView | null, now: number, agent?: string) {
  const fullest = (id: string) => {
    const used = (view?.providers[id]?.limits ?? [])
      .filter((l) => !isStale(l, now))
      .map((l) => l.usedPercent);
    return used.length ? { agent: id, percent: Math.max(...used) } : null;
  };
  const all = Object.keys(view?.providers ?? {}).flatMap((id) => fullest(id) ?? []);
  return (
    (agent && fullest(agent)) ||
    all.reduce<(typeof all)[number] | null>(
      (top, x) => (top && top.percent >= x.percent ? top : x),
      null,
    )
  );
}

/** 1234 -> "1k", 2_500_000 -> "2.5M". */
export function compact(n: number) {
  if (n >= 1e9) return `${(n / 1e9).toFixed(1)}B`;
  if (n >= 1e6) return `${(n / 1e6).toFixed(1)}M`;
  if (n >= 1e3) return `${Math.round(n / 1e3)}k`;
  return String(n);
}

/** Colour token by how close the limit is. */
export function tone(percent: number) {
  if (percent >= 85) return "text-danger";
  if (percent >= 60) return "text-warning";
  return "text-primary";
}

/** "2h 14m" / "2 h 14 min" by language; under a minute reads "<1m". */
export function duration(ms: number) {
  const m = Math.floor(Math.max(0, ms) / 60000);
  if (m < 1) return t("durLess");
  const d = Math.floor(m / 1440);
  if (d > 0) return t("durDH", { d, h: Math.floor((m % 1440) / 60) });
  const h = Math.floor(m / 60);
  return h > 0 ? t("durHM", { h, m: m % 60 }) : t("durM", { m });
}
