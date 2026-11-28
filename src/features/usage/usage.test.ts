import { describe, expect, it } from "vitest";
import type { Limit, UsageView } from "../../shared/ipc";
import { headline } from "./usage";

const NOW = 1_000_000_000;
const limit = (usedPercent: number, resetsAt: number | null = null): Limit => ({
  windowMinutes: 300,
  usedPercent,
  resetsAt,
});
const view = (providers: Record<string, Limit[]>): UsageView => ({
  providers: Object.fromEntries(
    Object.entries(providers).map(([id, limits]) => [id, { limits, plan: null, updatedAt: NOW }]),
  ),
  sessions: [],
  tokens: {
    blockStart: 0,
    block: { input: 0, output: 0, cacheCreation: 0, cacheRead: 0 },
    hourly: [],
  },
});

describe("headline", () => {
  const v = view({ claude: [limit(80)], codex: [limit(10), limit(30)], kimi: [limit(95)] });

  it("prefers the focused agent's fullest limit", () => {
    expect(headline(v, NOW, "codex")).toEqual({ agent: "codex", percent: 30 });
  });

  it("falls back to the most-used provider", () => {
    expect(headline(v, NOW)).toEqual({ agent: "kimi", percent: 95 });
    expect(headline(v, NOW, "opencode")).toEqual({ agent: "kimi", percent: 95 });
  });

  it("ignores limits that already reset", () => {
    const stale = view({ claude: [limit(99, NOW / 1000 - 1)], codex: [limit(20)] });
    expect(headline(stale, NOW, "claude")).toEqual({ agent: "codex", percent: 20 });
  });

  it("is null when nothing is known", () => {
    expect(headline(null, NOW)).toBeNull();
    expect(headline(view({}), NOW, "claude")).toBeNull();
  });
});
