import { useEffect, useState } from "react";
import { INTEGRATIONS } from "../../shared/agents";
import { t } from "../../shared/i18n";
import { api, type Limit, type ProviderUsage, type Tokens, type UsageView } from "../../shared/ipc";
import { panesOf, useSession } from "../../shared/session";
import { AgentIcon } from "../../shared/ui/AgentIcon";
import { useNow } from "../../shared/useNow";
import { compact, duration, isStale, tone } from "./usage";

/** What the user spent; cache traffic is shown apart. */
const spent = (x: Tokens) => x.input + x.output;
const cached = (x: Tokens) => x.cacheCreation + x.cacheRead;
const total = (x: Tokens) => spent(x) + cached(x);
const add = (a: Tokens, b: Tokens): Tokens => ({
  input: a.input + b.input,
  output: a.output + b.output,
  cacheCreation: a.cacheCreation + b.cacheCreation,
  cacheRead: a.cacheRead + b.cacheRead,
});
const NONE: Tokens = { input: 0, output: 0, cacheCreation: 0, cacheRead: 0 };

function windowLabel(minutes: number) {
  if (minutes === 300) return t("usage5h");
  if (minutes === 10080) return t("usageWeekly");
  if (minutes === 43200) return t("usage30d");
  if (minutes === 0) return "";
  return `${minutes} min`;
}

function Bar({ percent, label }: { percent: number; label?: string }) {
  const shown = Math.min(100, Math.max(0, percent));
  return (
    // biome-ignore lint/a11y/useSemanticElements: a <meter> can't take this custom fill
    <div
      role="meter"
      aria-label={label}
      aria-valuemin={0}
      aria-valuemax={100}
      aria-valuenow={Math.round(shown)}
      className="h-1.5 overflow-hidden rounded-full bg-hover"
    >
      <div
        className={`h-full rounded-full bg-linear-to-r from-current/60 to-current transition-[width] duration-500 ${tone(percent)}`}
        style={{ width: `${shown}%` }}
      />
    </div>
  );
}

function LimitRow({ limit, now }: { limit: Limit; now: number }) {
  const reset = limit.resetsAt === null ? null : limit.resetsAt * 1000;
  // A passed reset time means the window started over: the reported percent is history.
  const stale = isStale(limit, now);
  return (
    <div className={`flex flex-col gap-1 ${stale ? "opacity-50" : ""}`}>
      <div className="flex items-baseline justify-between">
        <span className="text-fg-muted">
          {[limit.label, windowLabel(limit.windowMinutes)].filter(Boolean).join(" · ")}
        </span>
        <span className="text-fg tabular-nums">
          {stale ? t("limitReset") : `${Math.round(limit.usedPercent)}%`}
        </span>
      </div>
      <Bar percent={stale ? 0 : limit.usedPercent} />
      {reset !== null && !stale && (
        <span
          className="text-2xs text-fg-subtle tabular-nums"
          title={new Date(reset).toLocaleString()}
        >
          {t("usageResetsIn", { time: duration(reset - now) })}
        </span>
      )}
    </div>
  );
}

function Provider(props: {
  agent: string;
  name: string;
  usage: ProviderUsage | null;
  now: number;
}) {
  if (!props.usage) return null;
  return (
    <section className="flex flex-col gap-3">
      <h3 className="flex items-center gap-2 font-medium text-fg">
        <AgentIcon agent={props.agent} className="size-4" />
        {props.name}
        {props.usage.plan && (
          <span className="rounded-full bg-hover px-1.5 font-normal text-2xs text-fg-muted">
            {props.usage.plan}
          </span>
        )}
      </h3>
      {props.usage.limits.map((l) => (
        <LimitRow key={`${l.label}-${l.windowMinutes}`} limit={l} now={props.now} />
      ))}
      <span className="text-2xs text-fg-subtle">
        {t("updatedAgo", { time: duration(props.now - props.usage.updatedAt) })}
      </span>
    </section>
  );
}

function Sparkline({ hourly, now }: { hourly: UsageView["tokens"]["hourly"]; now: number }) {
  const max = Math.max(1, ...hourly.map((h) => total(h.tokens)));
  const currentHour = Math.floor(now / 3600000) * 3600;
  return (
    <svg viewBox="0 0 96 24" className="h-6 w-full" preserveAspectRatio="none" aria-hidden>
      {hourly.map((h, i) => {
        const height = Math.max(1, (total(h.tokens) / max) * 22);
        return (
          <rect
            key={h.hour}
            x={i * 4 + 0.5}
            y={24 - height}
            width="3"
            height={height}
            rx="1"
            className="fill-primary"
            opacity={h.hour === currentHour ? 1 : 0.45}
          />
        );
      })}
    </svg>
  );
}

function Stat({ label, tokens }: { label: string; tokens: Tokens }) {
  return (
    <div className="flex min-w-0 flex-1 flex-col">
      <span className="text-2xs text-fg-subtle">{label}</span>
      <span className="font-medium text-fg tabular-nums">{compact(spent(tokens))}</span>
      <span className="flex flex-wrap gap-x-2 text-2xs text-fg-subtle tabular-nums">
        <span>
          {t("usageIO", { input: compact(tokens.input), output: compact(tokens.output) })}
        </span>
        <span>{t("usageCache", { n: compact(cached(tokens)) })}</span>
      </span>
    </div>
  );
}

export function UsagePopover({
  view,
  focused,
  onFocusPane,
}: {
  view: UsageView | null;
  /** The focused pane's agent: the provider shown first. */
  focused?: string;
  onFocusPane?: () => void;
}) {
  const spaces = useSession((s) => s.view);
  const now = useNow(30_000);
  const [integration, setIntegration] = useState(true);
  const [picked, setPicked] = useState<string>();
  useEffect(() => {
    void api.integrationsInstalled().then(
      (l) => setIntegration(l.includes("claude")),
      () => {},
    );
  }, []);

  // A provider not used for a week (an old Codex session, say) is noise, not usage.
  const known = INTEGRATIONS.filter(
    ({ id }) => view?.providers[id] && now - view.providers[id].updatedAt < 7 * 86_400_000,
  );
  const empty = known.length === 0;
  const ids = known.map((p) => p.id);
  const active = [picked, focused].find((id) => id && ids.includes(id)) ?? ids[0];
  // shortcut: local midnight via the browser clock; a pre-midnight bucket straddling a half-hour offset is counted whole.
  const midnight = new Date(now).setHours(0, 0, 0, 0) / 1000;
  const today = (view?.tokens.hourly ?? [])
    .filter((h) => h.hour + 3600 > midnight)
    .reduce((sum, h) => add(sum, h.tokens), NONE);
  const hasTokens = total(view?.tokens.block ?? NONE) > 0 || total(today) > 0;

  return (
    <div className="flex flex-col gap-4 text-body">
      {known.length > 1 && (
        <div className="flex gap-1">
          {known.map(({ id, name }) => (
            <button
              key={id}
              type="button"
              aria-pressed={id === active}
              aria-label={t("usageShowProvider", { name })}
              title={name}
              onClick={() => setPicked(id)}
              className="flex size-7 items-center justify-center rounded-md text-fg-muted transition-colors duration-150 hover:bg-hover aria-pressed:bg-selected aria-pressed:text-fg"
            >
              <AgentIcon agent={id} className="size-4" />
            </button>
          ))}
        </div>
      )}
      {known
        .filter(({ id }) => id === active)
        .map(({ id, name }) => (
          <Provider key={id} agent={id} name={name} usage={view?.providers[id] ?? null} now={now} />
        ))}
      {empty && !hasTokens && (
        <div className="flex flex-col gap-1 text-fg-muted">
          <p>{t("usageEmpty")}</p>
          {!integration && <p className="text-2xs text-fg-subtle">{t("usageIntegrationOff")}</p>}
        </div>
      )}
      {empty && hasTokens && <p className="text-2xs text-fg-subtle">{t("usageNoLimits")}</p>}
      {view && hasTokens && (active === "claude" || empty) && (
        <section className="flex flex-col gap-2 border-line border-t pt-3">
          <div className="flex gap-4">
            <Stat label={t("usageBlock")} tokens={view.tokens.block} />
            <Stat label={t("usageToday")} tokens={today} />
          </div>
          <Sparkline hourly={view.tokens.hourly} now={now} />
        </section>
      )}
      {view && view.sessions.length > 0 && (
        <section className="flex flex-col gap-2 border-line border-t pt-3">
          <h3 className="text-2xs text-fg-subtle">{t("usageSessions")}</h3>
          {view.sessions.map((s) => {
            const space = spaces?.spaces.find((sp) =>
              sp.tabs.some((tab) => panesOf(tab.layout).includes(s.pane)),
            )?.name;
            return (
              <button
                key={s.pane}
                type="button"
                onClick={() => {
                  void api.paneFocus(s.pane);
                  onFocusPane?.();
                }}
                className="flex flex-col gap-1 rounded-md py-1 text-left hover:bg-hover"
              >
                <span className="flex items-center gap-2">
                  <AgentIcon agent={s.agent} className="size-4 shrink-0" />
                  <span className="min-w-0 flex-1 truncate text-fg">{s.model ?? s.agent}</span>
                  {space && <span className="truncate text-2xs text-fg-subtle">{space}</span>}
                  {s.costUsd !== null && (
                    <span className="text-fg-muted tabular-nums">${s.costUsd.toFixed(2)}</span>
                  )}
                </span>
                {s.percent !== null && s.usedTokens !== null && s.limit !== null && (
                  <span className="flex items-center gap-2" title={t("usageContext")}>
                    <span className="flex-1">
                      <Bar percent={s.percent} label={t("usageContext")} />
                    </span>
                    <span className="text-2xs text-fg-subtle tabular-nums">
                      {Math.round(s.percent)}% · {compact(s.usedTokens)} / {compact(s.limit)}
                    </span>
                  </span>
                )}
              </button>
            );
          })}
        </section>
      )}
    </div>
  );
}
