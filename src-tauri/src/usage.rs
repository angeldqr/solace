//! Usage meter: Claude's and Antigravity's rate limits arrive from their status lines, Codex's and
//! the token totals are read from the files those tools keep, and Kimi Code's and OpenCode Go's
//! come from their servers while the agent runs in a pane with its integration on.

use crate::Locked;
use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::Serialize;
use serde_json::Value;
use solace_core::agents::ScreenContext;
use solace_core::terminals::PaneId;
use solace_core::usage::{
    ClaudeSession, ContextUse, Limit, ProviderUsage, Tokens, parse_agent_status,
    parse_antigravity_quota, parse_claude_status, parse_kimi_usages, parse_opencode_go,
};
use solace_infra::usage::{ClaudeLog, CodexCache, CodexContext};
use tauri::{AppHandle, Emitter, Manager, State};

use crate::{AppState, Shared};

/// Context of Codex panes is polled this often; the heavier reads every `EVERY`.
const TICK: Duration = Duration::from_secs(5);
const EVERY: Duration = Duration::from_secs(30);
const FIVE_HOURS: u64 = 5 * 3600;
/// A provider's server is asked this often, per agent.
const NET_EVERY: Duration = Duration::from_secs(300);
const NET_TIMEOUT: Duration = Duration::from_secs(10);

#[derive(Default)]
pub struct UsageState {
    /// By agent id.
    providers: BTreeMap<String, ProviderUsage>,
    /// From status lines: (agent id, session).
    sessions: HashMap<PaneId, (String, ClaudeSession)>,
    /// Context of the Codex panes read from its rollouts: (agent id, context).
    contexts: HashMap<PaneId, (String, ContextUse)>,
    /// Context an agent prints on its own screen, kept while the agent runs.
    pub(crate) screens: HashMap<PaneId, ScreenContext>,
    tokens: TokensView,
}

#[derive(Default, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
struct TokensView {
    block_start: u64,
    block: Tokens,
    hourly: Vec<Hour>,
}

#[derive(Clone, PartialEq, Serialize)]
struct Hour {
    hour: u64,
    tokens: Tokens,
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
struct SessionUsage {
    pane: PaneId,
    agent: String,
    model: Option<String>,
    used_tokens: Option<u64>,
    limit: Option<u64>,
    percent: Option<f64>,
    cost_usd: Option<f64>,
}

impl SessionUsage {
    fn new(
        pane: PaneId,
        agent: &str,
        model: Option<String>,
        cost: Option<f64>,
        c: Option<&ContextUse>,
    ) -> Self {
        SessionUsage {
            pane,
            agent: agent.to_string(),
            model: model.or_else(|| c?.model.clone()),
            used_tokens: c.map(|c| c.used),
            limit: c.and_then(|c| c.limit),
            percent: c.and_then(ContextUse::percent),
            cost_usd: cost,
        }
    }

    /// What the agent's screen says wins over the rollout; the window size follows from both
    /// numbers when the footer gives them.
    fn with_screen(mut self, screen: &ScreenContext) -> Self {
        if let Some(used) = screen.used {
            self.used_tokens = Some(used);
        }
        if let Some(percent) = screen.percent {
            self.percent = Some(percent);
            if screen.limit.is_some() {
                self.limit = screen.limit;
            // An integer percent below 10 gives a limit off by up to 50%; only derive it above that.
            } else if let (Some(used), true) = (screen.used, percent >= 10.0) {
                self.limit = Some((used as f64 / (percent / 100.0)).round() as u64);
            }
        }
        self
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UsageView {
    providers: BTreeMap<String, ProviderUsage>,
    sessions: Vec<SessionUsage>,
    tokens: TokensView,
}

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

fn home_dir(var: &str, default: &str) -> Option<PathBuf> {
    std::env::var_os(var).map(PathBuf::from).or_else(|| {
        let home = std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME"))?;
        Some(PathBuf::from(home).join(default))
    })
}

/// Panes of closed terminals drop out here, so a finished session never lingers.
pub fn view(state: &AppState) -> UsageView {
    let claude = state.usage.sessions.iter().map(|(pane, (agent, s))| {
        let (model, cost) = (s.model.clone(), s.cost_usd);
        let session = SessionUsage::new(*pane, agent, model, cost, s.context.as_ref());
        // The status line knows nothing right after /compact; /context on screen fills the gap.
        match (&s.context, state.usage.screens.get(pane)) {
            (None, Some(screen)) => session.with_screen(screen),
            _ => session,
        }
    });
    let mut panes: Vec<PaneId> = state
        .usage
        .contexts
        .keys()
        .chain(state.usage.screens.keys())
        .filter(|p| !state.usage.sessions.contains_key(p))
        .copied()
        .collect();
    panes.sort_by_key(|p| p.0);
    panes.dedup();
    let others = panes.into_iter().filter_map(|pane| {
        let rollout = state.usage.contexts.get(&pane);
        let agent = match rollout {
            Some((agent, _)) => agent,
            None => crate::agents::agent_in(state, pane)?.0,
        };
        let session = SessionUsage::new(pane, agent, None, None, rollout.map(|(_, c)| c));
        Some(match state.usage.screens.get(&pane) {
            Some(screen) => session.with_screen(screen),
            None => session,
        })
    });
    let mut sessions: Vec<SessionUsage> = claude
        .chain(others)
        .filter(|s| state.ptys.contains_key(&s.pane))
        .collect();
    sessions.sort_by_key(|s| s.pane.0);
    UsageView {
        providers: state.usage.providers.clone(),
        sessions,
        tokens: state.usage.tokens.clone(),
    }
}

/// How full a provider's fullest limit is, ignoring windows that have already reset. `None`
/// when nothing is known (and always for agents whose usage Solace doesn't read).
pub fn used_percent(state: &AppState, kind: &str) -> Option<f64> {
    fullest(&state.usage.providers.get(kind)?.limits, now_secs())
}

/// Whether a provider has no usage left: `Some` when its fullest limit is at 100%, holding when the
/// latest of those windows resets (unix seconds, `None` if unknown). Only for agents with a meter.
pub fn quota_out(state: &AppState, kind: &str) -> Option<Option<u64>> {
    out_of_quota(&state.usage.providers.get(kind)?.limits, now_secs())
}

// shortcut: Antigravity buckets use the latest reset, not the first that frees room.
fn out_of_quota(limits: &[Limit], now: u64) -> Option<Option<u64>> {
    if fullest(limits, now)? < 100.0 {
        return None;
    }
    let full = limits
        .iter()
        .filter(|l| l.used_percent >= 100.0 && l.resets_at.is_none_or(|at| at > now));
    Some(full.filter_map(|l| l.resets_at).max())
}

/// Windows with a length all apply, so the fullest counts. Labelled buckets (Antigravity's model
/// families) are alternatives: the CLI still has room while one of them does.
fn fullest(limits: &[Limit], now: u64) -> Option<f64> {
    let fresh = || {
        limits
            .iter()
            .filter(|l| l.resets_at.is_none_or(|at| at > now))
    };
    let (labelled, plain): (Vec<_>, Vec<_>) = fresh().partition(|l| l.label.is_some());
    let least = labelled.iter().map(|l| l.used_percent).reduce(f64::min);
    let most = plain.iter().map(|l| l.used_percent).reduce(f64::max);
    match (least, most) {
        (Some(a), Some(b)) => Some(a.max(b)),
        (a, b) => a.or(b),
    }
}

#[tauri::command]
pub fn usage_get(state: State<Shared>) -> UsageView {
    view(&state.locked())
}

/// Keeps the new report only if it says something new, so the status line firing every few
/// hundred milliseconds doesn't wake the UI.
fn merge(
    map: &mut BTreeMap<String, ProviderUsage>,
    agent: &str,
    limits: Option<Vec<Limit>>,
    plan: Option<String>,
    at: u64,
) -> bool {
    let Some(limits) = limits else { return false };
    let slot = map.get(agent);
    if slot.is_some_and(|u| u.limits == limits && (plan.is_none() || u.plan == plan)) {
        return false;
    }
    let plan = plan.or_else(|| slot.and_then(|u| u.plan.clone()));
    map.insert(
        agent.to_string(),
        ProviderUsage {
            limits,
            plan,
            updated_at: at,
        },
    );
    true
}

/// A `solace statusline` report from an agent's pane; Claude's and Antigravity's carry limits.
pub fn report(app: &AppHandle, pane: Option<PaneId>, agent: &str, status: &Value) {
    let (limits, session) = match agent {
        "claude" => parse_claude_status(status),
        "antigravity" => (
            parse_antigravity_quota(status, now_secs()),
            parse_agent_status(agent, status),
        ),
        _ => (None, parse_agent_status(agent, status)),
    };
    let plan = (agent == "antigravity")
        .then(|| status.get("plan_tier")?.as_str().map(str::to_string))
        .flatten();
    let session = (agent.to_string(), session);
    let state = app.state::<Shared>();
    let mut state = state.locked();
    let at = now_secs() * 1000;
    let mut changed = merge(&mut state.usage.providers, agent, limits, plan, at);
    if let Some(pane) = pane
        && state.usage.sessions.get(&pane) != Some(&session)
    {
        // A /context read from screen is only a stopgap until the status line knows again, and is
        // stale once a /compact empties it.
        let knew = state
            .usage
            .sessions
            .get(&pane)
            .is_some_and(|(_, s)| s.context.is_some());
        if session.1.context.is_some() || knew {
            state.usage.screens.remove(&pane);
        }
        state.usage.sessions.insert(pane, session);
        changed = true;
    }
    if changed {
        let _ = app.emit("usage", view(&state));
    }
}

/// Agents with a server-side meter that run in some pane, and whose integration is on, each with
/// the shell pids of the panes running it.
fn networked_agents(app: &AppHandle) -> Vec<(&'static str, Vec<u32>)> {
    let Ok(home) = crate::settings::home() else {
        return Vec::new();
    };
    let mut kinds: Vec<(&'static str, Vec<u32>)> = Vec::new();
    {
        let state = app.state::<Shared>();
        let state = state.locked();
        for &pane in state.agents.keys() {
            let Some((agent, _)) = crate::agents::agent_in(&state, pane) else {
                continue;
            };
            if !["kimi", "opencode"].contains(&agent) {
                continue;
            }
            let pid = state.ptys.get(&pane).and_then(|p| p.pid());
            match kinds.iter_mut().find(|(a, _)| *a == agent) {
                Some((_, pids)) => pids.extend(pid),
                None => kinds.push((agent, pid.into_iter().collect())),
            }
        }
    }
    kinds.sort_unstable();
    kinds.retain(|(a, _)| solace_infra::integrations::installed(a, &home));
    kinds
}

fn read_json(path: PathBuf) -> Option<Value> {
    serde_json::from_slice(&std::fs::read(path).ok()?).ok()
}

/// The sign-in Kimi Code saved. Skipped when the token is about to expire (the CLI refreshes it on
/// next use) or when an override (env of Solace or of a pane running Kimi, or config.toml) may
/// point the CLI elsewhere, so the token never goes to a host it was not issued for.
fn kimi_token(panes: &[u32]) -> Option<String> {
    const KEYS: [&str; 3] = [
        "KIMI_CODE_BASE_URL",
        "KIMI_CODE_OAUTH_HOST",
        "KIMI_OAUTH_HOST",
    ];
    if KEYS.iter().any(|k| std::env::var_os(k).is_some())
        || panes
            .iter()
            .any(|&pid| solace_infra::processes::tree_has_env(pid, &KEYS))
    {
        return None;
    }
    let dir = home_dir("KIMI_CODE_HOME", ".kimi-code")?;
    if std::fs::read_to_string(dir.join("config.toml"))
        .is_ok_and(|t| t.contains("oauth_host") || t.contains("base_url"))
    {
        return None;
    }
    let creds = read_json(dir.join("credentials/kimi-code.json"))?;
    let expires = creds.get("expires_at")?.as_f64()? as u64;
    let token = creds.get("access_token")?.as_str()?;
    (expires > now_secs() + 5 && !token.is_empty()).then(|| token.to_string())
}

/// OpenCode 1.x's `/connect` key for the Go plan.
// shortcut: OPENCODE_API_KEY and OpenCode 2's SQLite store are not read, upgrade on demand.
fn opencode_go_key() -> Option<String> {
    let base = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| Some(crate::settings::home().ok()?.join(".local/share")))?;
    let auth = read_json(base.join("opencode/auth.json"))?;
    let entry = auth.get("opencode-go")?;
    if entry.get("type")?.as_str()? != "api" {
        return None;
    }
    Some(entry.get("key")?.as_str()?.trim().to_string()).filter(|k| !k.is_empty())
}

/// GET with a bearer token. Nothing of the token or the failure is kept: callers only learn
/// whether a JSON answer came back.
fn fetch(url: &str, token: &str) -> Option<Value> {
    // rustls panics without a process-wide provider; the updater installs it lazily, so may we.
    let _ = rustls::crypto::ring::default_provider().install_default();
    tauri::async_runtime::block_on(async {
        let client = reqwest::Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .timeout(NET_TIMEOUT)
            .build()
            .ok()?;
        let res = client.get(url).bearer_auth(token).send().await.ok()?;
        if !res.status().is_success() {
            return None;
        }
        res.json().await.ok()
    })
}

fn fetch_limits(agent: &str, panes: &[u32]) -> Option<Vec<Limit>> {
    match agent {
        "kimi" => parse_kimi_usages(&fetch(
            "https://api.kimi.com/coding/v1/usages",
            &kimi_token(panes)?,
        )?),
        "opencode" => parse_opencode_go(&fetch(
            "https://opencode.ai/zen/go/v1/usage",
            &opencode_go_key()?,
        )?),
        _ => None,
    }
}

/// Codex panes, with the folder each works in.
fn context_panes(app: &AppHandle) -> Vec<(PaneId, &'static str, PathBuf)> {
    let state = app.state::<Shared>();
    let state = state.locked();
    state
        .agents
        .keys()
        .filter_map(|&pane| {
            let (agent, _) = crate::agents::agent_in(&state, pane)?;
            // Task workers run in their own worktree, not the space's folder.
            let root = crate::tasks::worktree_of(&state, pane)
                .unwrap_or(state.session.pane_root(pane)?.to_path_buf());
            (agent == "codex").then_some((pane, agent, root))
        })
        .collect()
}

pub fn watch(app: AppHandle) {
    let mut log = ClaudeLog::default();
    let mut codex = CodexCache::default();
    let mut codex_ctx = CodexContext::default();
    let codex_home = home_dir("CODEX_HOME", ".codex");
    let projects = home_dir("CLAUDE_CONFIG_DIR", ".claude").map(|d| d.join("projects"));
    let mut heavy: Option<std::time::Instant> = None;
    let mut asked: HashMap<&str, std::time::Instant> = HashMap::new();
    let mut served: Vec<(&str, Vec<Limit>)> = Vec::new();
    let mut codex_usage = None;
    let mut tokens = None;
    loop {
        // File reads happen outside the state lock.
        let now = now_secs();
        if heavy.is_none_or(|t| t.elapsed() >= EVERY) {
            heavy = Some(std::time::Instant::now());
            codex_usage = codex_home.as_deref().and_then(|h| codex.read(h));
            if let Some(p) = &projects {
                log.scan(p, now);
            }
            let reset = app
                .state::<Shared>()
                .locked()
                .usage
                .providers
                .get("claude")
                .and_then(|u| u.limits.iter().find(|l| l.window_minutes == 300)?.resets_at);
            // The 5-hour block ends at the reset; if unknown, approximate with the last 5 hours.
            let block_start = reset
                .filter(|r| *r > now)
                .map_or(now.saturating_sub(FIVE_HOURS), |r| r - FIVE_HOURS);
            tokens = Some(TokensView {
                block_start,
                block: log.totals_since(block_start),
                hourly: log
                    .hourly(now)
                    .into_iter()
                    .map(|(hour, tokens)| Hour { hour, tokens })
                    .collect(),
            });
        }
        for (agent, panes) in networked_agents(&app) {
            if asked.get(agent).is_some_and(|t| t.elapsed() < NET_EVERY) {
                continue;
            }
            asked.insert(agent, std::time::Instant::now());
            if let Some(limits) = fetch_limits(agent, &panes) {
                served.push((agent, limits));
            }
        }
        let contexts: HashMap<PaneId, (String, ContextUse)> = context_panes(&app)
            .into_iter()
            .filter_map(|(pane, agent, root)| {
                let ctx = codex_home
                    .as_deref()
                    .and_then(|h| codex_ctx.read(h, &root))?;
                Some((pane, (agent.to_string(), ctx)))
            })
            .collect();
        {
            let state = app.state::<Shared>();
            let mut state = state.locked();
            let live: Vec<PaneId> = state.ptys.keys().copied().collect();
            let before = view(&state);
            state.usage.sessions.retain(|p, _| live.contains(p));
            state.usage.contexts = contexts;
            if let Some(t) = tokens.take() {
                state.usage.tokens = t;
            }
            let at = now * 1000;
            if let Some(codex) = codex_usage.take() {
                state.usage.providers.insert("codex".into(), codex);
            }
            for (agent, limits) in served.drain(..) {
                merge(&mut state.usage.providers, agent, Some(limits), None, at);
            }
            let after = view(&state);
            if before != after {
                let _ = app.emit("usage", after);
            }
        }
        thread::sleep(TICK);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn limit(used_percent: f64, label: Option<&str>, resets_at: Option<u64>) -> Limit {
        Limit {
            window_minutes: 0,
            used_percent,
            resets_at,
            label: label.map(str::to_string),
        }
    }

    #[test]
    fn one_full_bucket_does_not_fill_a_labelled_provider() {
        let buckets = [limit(100.0, Some("a"), None), limit(30.0, Some("b"), None)];
        assert_eq!(fullest(&buckets, 10), Some(30.0));
        let mixed = [
            limit(100.0, Some("a"), None),
            limit(30.0, Some("b"), None),
            limit(60.0, None, None),
        ];
        assert_eq!(fullest(&mixed, 10), Some(60.0));
        let stale = [limit(90.0, None, Some(5)), limit(20.0, None, None)];
        assert_eq!(fullest(&stale, 10), Some(20.0));
    }

    #[test]
    fn out_of_quota_needs_every_alternative_full_and_names_the_reset() {
        let plain = [limit(100.0, None, Some(500)), limit(40.0, None, Some(900))];
        assert_eq!(out_of_quota(&plain, 10), Some(Some(500)));
        let open_bucket = [
            limit(100.0, Some("a"), Some(500)),
            limit(30.0, Some("b"), None),
        ];
        assert_eq!(out_of_quota(&open_bucket, 10), None);
        let all_full = [
            limit(100.0, Some("a"), Some(500)),
            limit(100.0, Some("b"), Some(700)),
        ];
        assert_eq!(out_of_quota(&all_full, 10), Some(Some(700)));
        // Its window has reset since the report, and nothing else is known.
        assert_eq!(out_of_quota(&[limit(100.0, None, Some(5))], 10), None);
        assert_eq!(out_of_quota(&[limit(100.0, None, None)], 10), Some(None));
        assert_eq!(out_of_quota(&[], 10), None);
    }
}
