//! Parallel tasks: `solace tasks start` turns a list of tasks into worker agents, each in its own
//! git worktree and pane, and keeps the board the UI shows. The rules live in solace-core.

use crate::Locked;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde::Serialize;
use serde_json::{Value, json};
use solace_core::agents::{AgentDef, AgentState, catalog};
use solace_core::tasks::{
    TaskSpec, TaskStatus, Tree, Wake, asked_line, batch_id, branch, ended_line, limit_line,
    pick_kind, retry_note, review_prompt, untold, validate, wake, wake_line, wake_text,
    worker_prompt,
};
use solace_core::terminals::PaneId;
use solace_infra::git;
use solace_infra::integrations::trust_worktree;
use tauri::{AppHandle, Emitter, State};

use crate::agents::agent_in;
use crate::orchestration::{
    Launched, close, focused_pane, launch, open_pane, wait_until, with_state,
};
use crate::usage::{quota_out, used_percent};
use crate::{AppState, Shared};

type Result<T = Value> = std::result::Result<T, String>;

/// A worker may sit on a folder-trust dialog for a while before the user gets to it.
const READY_WITHIN: Duration = Duration::from_secs(600);
const SUMMARY_MAX: usize = 4000;
/// A worker whose agent has been gone from its pane this long counts as closed.
const AGENT_GONE_AFTER: Duration = Duration::from_secs(20);
/// How long to wait for a closed pane's processes to let go of their worktree.
const EXIT_WITHIN: Duration = Duration::from_secs(5);
const QUESTION_MAX: usize = 2000;
/// `tasks clean --orphans` leaves younger worktree folders alone (see `clean_orphans`).
const ORPHAN_MIN_AGE: Duration = Duration::from_secs(60);
/// The CLIs whose usage Solace reads, so `auto` can tell which has room.
// shortcut: only CLIs with a usage meter compete; others must be named, add them when they get meters.
const METERED: [&str; 5] = ["claude", "codex", "antigravity", "kimi", "opencode"];

pub struct Batch {
    id: String,
    lead: Option<PaneId>,
    /// The repository's top folder; `None` when the workers share a plain folder.
    top: Option<PathBuf>,
    wsl: bool,
    /// The folder the batch was started in: where a retried task of a shared batch works.
    folder: PathBuf,
    base: Option<String>,
    created: u64,
    tasks: Vec<Task>,
    /// Keys of the facts the lead has been told (or needs no telling): see `facts`.
    told: Vec<String>,
    events: Vec<Event>,
    /// News for the lead is waiting behind the user's draft.
    held: bool,
    /// When the lead's agent was last seen in its pane: a lead restarting its CLI isn't gone.
    lead_seen: Option<Instant>,
}

const EVENTS_MAX: usize = 200;

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Event {
    at: u64,
    task: Option<String>,
    agent: Option<&'static str>,
    kind: EventKind,
    text: Option<String>,
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum EventKind {
    Started,
    Checking,
    ChecksFailed,
    Done,
    Failed,
    Closed,
    LeadGone,
    Asked,
    Replied,
    Limit,
    Retried,
    Review,
}

fn record(events: &mut Vec<Event>, task: Option<&Task>, kind: EventKind, text: Option<String>) {
    events.push(Event {
        at: now_ms(),
        task: task.map(|t| t.id.clone()),
        agent: task.map(|t| t.kind),
        kind,
        text,
    });
    if events.len() > EVENTS_MAX {
        events.drain(..events.len() - EVENTS_MAX);
    }
}

pub struct Task {
    id: String,
    title: String,
    /// The spec's prompt as given: a retry hands it to the next CLI.
    prompt: String,
    kind: &'static str,
    /// `None` when its pane could not be opened.
    pane: Option<PaneId>,
    branch: Option<String>,
    worktree: Option<PathBuf>,
    /// The commit its worktree started from; `None` in a shared folder.
    base: Option<String>,
    status: TaskStatus,
    summary: Option<String>,
    error: Option<String>,
    since: u64,
    /// When an agent was last seen in the pane.
    seen: Option<Instant>,
    /// Its agent was there and has been gone for a while (the pane is a plain shell now).
    gone: bool,
    /// Whether the project's checks passed when it reported done; `None` before, or with none.
    checks: Option<bool>,
    /// Other tasks of the batch that changed the same files.
    conflicts: Vec<Conflict>,
    /// Lines waiting to be typed into the worker's pane once its agent is idle.
    outbox: Vec<String>,
    /// What the worker asked and nobody has answered yet.
    question: Option<String>,
    /// 1 at start, one more for each retry.
    attempt: u32,
    /// Its CLI is out of usage, so it may be stuck.
    limited: bool,
}

#[derive(Clone, PartialEq, Serialize)]
pub struct Conflict {
    task: String,
    files: Vec<String>,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskView {
    id: String,
    title: String,
    kind: &'static str,
    pane: Option<PaneId>,
    branch: Option<String>,
    worktree: Option<String>,
    base: Option<String>,
    status: TaskStatus,
    /// What the agent in the pane is doing right now; `None` when no agent runs there.
    agent_state: Option<AgentState>,
    summary: Option<String>,
    error: Option<String>,
    since: u64,
    checks: Option<bool>,
    conflicts: Vec<Conflict>,
    question: Option<String>,
    attempt: u32,
    limited: bool,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BatchView {
    id: String,
    lead: Option<PaneId>,
    repo: Option<String>,
    base: Option<String>,
    created_at: u64,
    tasks: Vec<TaskView>,
    events: Vec<Event>,
    held: bool,
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as u64)
}

/// A task whose pane went away, or whose agent quit, before it reported reads as closed. An agent
/// started again in the pane brings it back.
fn status_of(s: &AppState, task: &Task) -> TaskStatus {
    let gone = task.gone || task.pane.is_none_or(|p| s.session.pane_root(p).is_none());
    match task.status {
        TaskStatus::Starting | TaskStatus::Running if gone => TaskStatus::Closed,
        status => status,
    }
}

/// Paths as shown to users and agents: one separator style.
fn shown(path: &Path) -> String {
    path.display().to_string().replace('\\', "/")
}

fn task_view(s: &AppState, t: &Task) -> TaskView {
    TaskView {
        id: t.id.clone(),
        title: t.title.clone(),
        kind: t.kind,
        pane: t.pane,
        branch: t.branch.clone(),
        worktree: t.worktree.as_deref().map(shown),
        base: t.base.clone(),
        status: status_of(s, t),
        agent_state: t.pane.and_then(|p| agent_in(s, p)).map(|(_, state)| state),
        summary: t.summary.clone(),
        error: t.error.clone().or_else(|| {
            (status_of(s, t) == TaskStatus::Closed && t.gone).then(|| "agent exited".into())
        }),
        since: t.since,
        checks: t.checks,
        conflicts: t.conflicts.clone(),
        question: t.question.clone(),
        attempt: t.attempt,
        limited: t.limited,
    }
}

/// The worktree a task's pane works in, if the pane belongs to a task that has one.
pub fn worktree_of(s: &AppState, pane: PaneId) -> Option<PathBuf> {
    s.batches
        .iter()
        .flat_map(|b| &b.tasks)
        .find(|t| t.pane == Some(pane))?
        .worktree
        .clone()
}

/// Called every few hundred milliseconds: notes which task panes still run an agent. True when a
/// task just changed between running and "agent exited", so the UI must hear about it.
pub fn observe(s: &mut AppState) -> bool {
    if s.batches.is_empty() {
        return false;
    }
    let present: Vec<PaneId> = s
        .batches
        .iter()
        .flat_map(|b| &b.tasks)
        .filter_map(|t| t.pane)
        .filter(|p| agent_in(s, *p).is_some())
        .collect();
    let quota: Vec<(&str, Option<Option<u64>>)> =
        METERED.iter().map(|k| (*k, quota_out(s, k))).collect();
    let leads: Vec<PaneId> = s
        .batches
        .iter()
        .filter_map(|b| b.lead)
        .filter(|p| agent_in(s, *p).is_some())
        .collect();
    let mut changed = false;
    for b in &mut s.batches {
        if b.lead.is_some_and(|p| leads.contains(&p)) {
            b.lead_seen = Some(Instant::now());
        }
        for t in &mut b.tasks {
            let Some(pane) = t.pane else { continue };
            let here = present.contains(&pane);
            if here {
                t.seen = Some(Instant::now());
            }
            let gone = matches!(t.status, TaskStatus::Starting | TaskStatus::Running)
                && !here
                && t.seen.is_some_and(|at| at.elapsed() >= AGENT_GONE_AFTER);
            if gone && !t.gone {
                record(&mut b.events, Some(t), EventKind::Closed, None);
            }
            changed |= gone != t.gone;
            t.gone = gone;
            // shortcut: a limit is known only as fresh as each meter (Codex 30 s, Kimi/OpenCode 5 min, none for qwen/copilot/cursor/amp).
            let active = matches!(t.status, TaskStatus::Starting | TaskStatus::Running);
            let out = quota
                .iter()
                .find(|q| active && q.0 == t.kind)
                .and_then(|q| q.1);
            if out.is_some() && !t.limited {
                let reset = out.flatten().map(|at| at.to_string());
                record(&mut b.events, Some(t), EventKind::Limit, reset);
            }
            changed |= out.is_some() != t.limited;
            t.limited = out.is_some();
        }
    }
    changed
}

/// What `wakes` decided: lines to type into panes, notices for leads that are gone (batch, line)
/// and whether the board changed.
pub struct Wakes {
    pub typed: Vec<(PaneId, String)>,
    pub orphaned: Vec<(String, String)>,
    pub changed: bool,
}

/// Why a worker stopped, in the first line that says.
fn why_stopped(t: &Task) -> String {
    let line = |text: &Option<String>| {
        text.as_deref()
            .and_then(|x| x.lines().find(|l| !l.trim().is_empty()))
            .map(str::to_string)
    };
    line(&t.summary)
        .or_else(|| line(&t.error))
        .unwrap_or_else(|| {
            if t.limited {
                "its CLI ran out of usage".into()
            } else {
                "its agent exited before reporting".into()
            }
        })
}

/// What the lead should hear about a batch right now, keyed so each is told once: the questions
/// and usage limits of tasks still going, then every task finished, or else each worker that
/// stopped without reporting.
fn facts(s: &AppState, b: &Batch) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    for t in b.tasks.iter().filter(|t| !status_of(s, t).finished()) {
        if let Some(question) = &t.question {
            let line = asked_line(&t.id, t.kind, &t.title, question);
            out.push((format!("ask:{}:{question}", t.id), line));
        }
        if t.limited {
            let resets_in = quota_out(s, t.kind)
                .flatten()
                .map(|at| Duration::from_secs(at.saturating_sub(now_ms() / 1000)));
            let line = limit_line(&t.id, kind_name(t.kind), &t.title, resets_in);
            out.push((format!("limit:{}:{}", t.id, t.kind), line));
        }
    }
    // Kept even once every task finished: a stop already told must not come back as news when
    // another task is retried.
    out.extend(
        b.tasks
            .iter()
            .filter(|t| matches!(status_of(s, t), TaskStatus::Failed | TaskStatus::Closed))
            .map(|t| {
                (
                    format!("end:{}", t.id),
                    ended_line(&t.id, t.kind, &t.title, &why_stopped(t)),
                )
            }),
    );
    if b.tasks.iter().all(|t| status_of(s, t).finished()) {
        let done = b
            .tasks
            .iter()
            .filter(|t| status_of(s, t) == TaskStatus::Done)
            .count();
        out.push(("all".into(), wake_line(&b.id, done, b.tasks.len())));
    }
    out
}

fn kind_name(kind: &'static str) -> &'static str {
    catalog()
        .iter()
        .find(|a| a.id == kind)
        .map_or(kind, |a| a.name.as_str())
}

/// Whether the user may be mid-message in `pane`.
fn drafting(s: &AppState, pane: PaneId) -> bool {
    s.typed
        .get(&pane)
        .is_some_and(|(at, left)| solace_core::tasks::drafting(at.elapsed(), *left == 0))
}

/// Notices to type into leads about news in their batch, and into workers about failed checks. A
/// lead that is busy or being typed to is asked again on the next call; one that is gone is
/// reported as such.
pub fn wakes(s: &mut AppState) -> Wakes {
    let mut out = Wakes {
        typed: Vec::new(),
        orphaned: Vec::new(),
        changed: false,
    };
    for i in 0..s.batches.len() {
        let b = &s.batches[i];
        let facts = facts(s, b);
        let mut told = b.told.clone();
        let news: Vec<(String, String)> = untold(&facts, &mut told).into_iter().cloned().collect();
        let state = b.lead.and_then(|p| agent_in(s, p)).map(|(_, state)| state);
        let drafting = b.lead.is_some_and(|p| drafting(s, p));
        // A lead whose agent was there a moment ago is restarting it (or a scan missed it).
        let coming_back = state.is_none()
            && b.lead.is_some_and(|p| s.session.pane_root(p).is_some())
            && b.lead_seen
                .is_some_and(|at| at.elapsed() < AGENT_GONE_AFTER);
        let lead = b.lead;
        let b = &mut s.batches[i];
        b.told = told;
        if news.is_empty() {
            out.changed |= b.held;
            b.held = false;
            continue;
        }
        let first = news[0].1.clone();
        let tell = |b: &mut Batch| b.told.extend(news.iter().map(|(k, _)| k.clone()));
        let wake = if coming_back {
            Wake::Later
        } else {
            wake(state, drafting)
        };
        match wake {
            Wake::Now => {
                let lines: Vec<&str> = news.iter().map(|(_, l)| l.as_str()).collect();
                out.typed.extend(lead.map(|p| (p, wake_text(&lines))));
                tell(b);
                out.changed |= b.held;
                b.held = false;
            }
            Wake::Later => {
                let held = drafting && state == Some(AgentState::Idle);
                out.changed |= held != b.held;
                b.held = held;
            }
            Wake::Skip => {
                record(
                    &mut b.events,
                    None,
                    EventKind::LeadGone,
                    Some(first.clone()),
                );
                out.orphaned.push((b.id.clone(), first));
                tell(b);
                out.changed = true;
            }
        }
    }
    let ready: Vec<(usize, usize)> = (0..s.batches.len())
        .flat_map(|i| (0..s.batches[i].tasks.len()).map(move |j| (i, j)))
        .filter(|&(i, j)| {
            let t = &s.batches[i].tasks[j];
            !t.outbox.is_empty()
                && t.pane.is_some_and(|p| {
                    agent_in(s, p).is_some_and(|(_, st)| st == AgentState::Idle) && !drafting(s, p)
                })
        })
        .collect();
    for (i, j) in ready {
        let t = &mut s.batches[i].tasks[j];
        out.typed.extend(
            t.pane
                .map(|p| (p, std::mem::take(&mut t.outbox).join("\n\n"))),
        );
    }
    out
}

fn batch_view(s: &AppState, b: &Batch) -> BatchView {
    BatchView {
        id: b.id.clone(),
        lead: b.lead,
        repo: b.top.as_deref().map(shown),
        base: b.base.clone(),
        created_at: b.created,
        tasks: b.tasks.iter().map(|t| task_view(s, t)).collect(),
        events: b.events.clone(),
        held: b.held,
    }
}

pub fn views(s: &AppState) -> Vec<BatchView> {
    s.batches.iter().map(|b| batch_view(s, b)).collect()
}

fn emit(app: &AppHandle, s: &AppState) {
    let _ = app.emit("tasks", views(s));
}

/// Changes one task (with its batch's event log) and tells the UI.
fn modify<T>(
    app: &AppHandle,
    task: &str,
    f: impl FnOnce(&mut Task, &mut Vec<Event>) -> T,
) -> Option<T> {
    with_state(app, |s| {
        let mut found = None;
        for b in &mut s.batches {
            if let Some(t) = b.tasks.iter_mut().find(|t| t.id == task) {
                found = Some(f(t, &mut b.events));
                break;
            }
        }
        emit(app, s);
        found
    })
}

#[tauri::command]
pub fn tasks_get(state: State<Shared>) -> Vec<BatchView> {
    views(&state.locked())
}

/// The "Clean up" button: closes the batch's panes and removes its worktrees, which git refuses
/// to do for one with uncommitted work.
#[tauri::command(async)]
pub fn tasks_clean(app: AppHandle, batch: String) -> std::result::Result<(), Value> {
    let reply = clean(&app, &batch, false, None).map_err(Value::String)?;
    match reply["failed"].as_array() {
        Some(failed) if !failed.is_empty() => Err(Value::Array(failed.clone())),
        _ => Ok(()),
    }
}

/// The metered CLIs on PATH, looked up once per request (each lookup walks the PATH folders).
/// Under WSL the agents live in the distro, where the Windows PATH can't tell: none.
fn installed_metered(wsl: bool) -> Vec<&'static str> {
    if wsl {
        return Vec::new();
    }
    METERED
        .iter()
        .copied()
        .filter(|kind| {
            catalog()
                .iter()
                .find(|a| a.id == *kind)
                .and_then(AgentDef::command)
                .is_some_and(solace_infra::system::on_path)
        })
        .collect()
}

/// The kind with the most room left among the `installed` agents whose usage is read, `exclude`d
/// ones aside. The lead's own kind competes too (and wins ties); `None` when nothing is left.
fn auto_kind(
    s: &AppState,
    lead: &'static str,
    installed: &[&'static str],
    exclude: &[&str],
) -> Option<&'static str> {
    let mut candidates: Vec<(&'static str, Option<f64>)> = METERED
        .iter()
        .copied()
        .filter(|kind| !exclude.contains(kind) && (*kind == lead || installed.contains(kind)))
        .map(|kind| (kind, used_percent(s, kind)))
        .collect();
    if !exclude.contains(&lead) && !candidates.iter().any(|c| c.0 == lead) {
        candidates.push((lead, used_percent(s, lead)));
    }
    let picked = pick_kind(lead, &candidates);
    candidates.iter().find(|c| c.0 == picked).map(|c| c.0)
}

/// The catalog entry for `want`, which must be on PATH unless `trusted`: under WSL (the Windows
/// PATH can't tell) or when it is the lead's own CLI, already running in a pane whose shell may
/// see more than Solace's own PATH (a macOS app opened from Finder, a CLI installed since).
fn agent_def(want: &str, trusted: bool) -> Result<&'static AgentDef> {
    let def = catalog()
        .iter()
        .find(|a| a.id == want && a.command().is_some())
        .ok_or_else(|| {
            let ids: Vec<&str> = catalog().iter().map(|a| a.id.as_str()).collect();
            format!(
                "unknown agent kind {want:?}; use one of: auto, {}",
                ids.join(", ")
            )
        })?;
    if !trusted && !def.command().is_some_and(solace_infra::system::on_path) {
        return Err(format!(
            "{want} is not installed: its command {:?} is not on PATH",
            def.command().unwrap_or_default()
        ));
    }
    Ok(def)
}

fn is_wsl(s: &AppState) -> bool {
    s.settings
        .shell
        .as_ref()
        .and_then(|p| p.file_stem())
        .is_some_and(|stem| stem.eq_ignore_ascii_case("wsl"))
}

struct Context {
    lead: PaneId,
    root: PathBuf,
    wsl: bool,
    batch: String,
    kinds: Vec<&'static AgentDef>,
}

fn context(
    s: &AppState,
    from: Option<PaneId>,
    kind: Option<&str>,
    specs: &[TaskSpec],
) -> Result<Context> {
    let lead = from
        .or_else(|| focused_pane(s))
        .ok_or("no pane to start tasks from")?;
    if s.batches
        .iter()
        .flat_map(|b| &b.tasks)
        .any(|t| t.pane == Some(lead))
    {
        return Err("this pane is a task worker: workers don't start other tasks".into());
    }
    let root = s
        .session
        .pane_root(lead)
        .ok_or("unknown pane")?
        .to_path_buf();
    let lead_agent = agent_in(s, lead).map(|(id, _)| id);
    let lead_kind = lead_agent.unwrap_or("claude");
    let wsl = is_wsl(s);
    let default = kind.unwrap_or(lead_kind);
    let wants_auto = specs
        .iter()
        .any(|spec| spec.kind.as_deref().unwrap_or(default) == "auto");
    let installed = if wants_auto {
        installed_metered(wsl)
    } else {
        Vec::new()
    };
    let mut kinds = Vec::new();
    for spec in specs {
        let want = spec.kind.as_deref().unwrap_or(default);
        let want = if want == "auto" {
            auto_kind(s, lead_kind, &installed, &[]).unwrap_or(lead_kind)
        } else {
            want
        };
        let def = agent_def(want, wsl || lead_agent == Some(want))?;
        kinds.push(def);
    }
    let mut secs = now_ms() / 1000;
    let mut batch = batch_id(secs);
    while s.batches.iter().any(|b| b.id == batch) {
        secs += 1;
        batch = batch_id(secs);
    }
    Ok(Context {
        lead,
        root,
        wsl,
        batch,
        kinds,
    })
}

pub fn start(
    app: &AppHandle,
    from: Option<PaneId>,
    cwd: Option<PathBuf>,
    kind: Option<String>,
    shared: bool,
    specs: Vec<TaskSpec>,
) -> Result {
    validate(&specs)?;
    let ctx = with_state(app, |s| context(s, from, kind.as_deref(), &specs))?;

    let folder = cwd
        .filter(|p| p.is_dir())
        .unwrap_or_else(|| ctx.root.clone());
    let text = folder.to_string_lossy();
    if text.starts_with(r"\\") && !text.starts_with(r"\\?\") {
        return Err("folders on the WSL file system (\\\\wsl$\\...) can't host tasks yet; open the folder by its Windows path".into());
    }
    let mut warnings: Vec<String> = Vec::new();
    let (top, base) = match git::toplevel(&folder, ctx.wsl)? {
        None if !shared => {
            return Err("this folder is not a git repository, so the workers would edit it all at the same time and step on each other's files. Run git init and make a first commit, or add --shared to accept that".into());
        }
        None => {
            warnings.push("not a git repository: the workers share this folder, so they may step on each other's files".into());
            (None, None)
        }
        Some(top) => {
            let base = git::head(&top, ctx.wsl)
                .map_err(|_| "commit at least once first: workers start from the latest commit")?;
            if git::is_dirty(&top, ctx.wsl).unwrap_or(false) {
                warnings.push(format!(
                    "workers start from HEAD {base}; your uncommitted changes aren't in their worktrees"
                ));
            }
            (Some(top), Some(base))
        }
    };

    // Verified before anything is created; a shared folder has no commits to start from.
    let mut bases: Vec<Option<String>> = Vec::new();
    for spec in &specs {
        bases.push(match (&top, &spec.base) {
            (Some(top), Some(b)) => Some(git::resolve_commit(top, b, ctx.wsl)?),
            (None, Some(_)) => {
                return Err("a task base needs a git repository (not --shared)".into());
            }
            _ => base.clone(),
        });
    }

    // Git runs without the state lock: it can take a while on a big repository.
    let n = specs.len();
    let mut branches: Vec<Option<String>> = Vec::new();
    let mut worktrees: Vec<Option<PathBuf>> = Vec::new();
    if let Some(top) = &top {
        for (i, spec) in specs.iter().enumerate() {
            let name = branch(&ctx.batch, i + 1, &spec.title);
            let rel = format!(".solace/worktrees/{}-{}", ctx.batch, i + 1);
            if let Err(err) = git::worktree_add(
                top,
                &rel,
                &name,
                bases[i].as_deref().unwrap_or("HEAD"),
                ctx.wsl,
            ) {
                // No pane exists yet, so undoing the ones made is all there is to do. The failed
                // one may have made its branch before failing.
                let _ = git::branch_delete(top, &name, ctx.wsl);
                for (rel, name) in worktrees.iter().flatten().zip(branches.iter().flatten()) {
                    let rel = rel_of(top, rel).unwrap_or_default();
                    let _ = git::worktree_remove(top, &rel, true, ctx.wsl);
                    let _ = git::branch_delete(top, name, ctx.wsl);
                }
                return Err(format!(
                    "could not create the worktree for task {}: {err}",
                    i + 1
                ));
            }
            worktrees.push(Some(top.join(&rel)));
            branches.push(Some(name));
        }
    } else {
        branches.resize(n, None);
        worktrees.resize(n, None);
    }

    let home = if ctx.wsl {
        None
    } else {
        crate::settings::home().ok()
    };
    // One trust pass per CLI: Claude's config file can be megabytes.
    let mut trust: Vec<Vec<(&'static str, String)>> = vec![Vec::new(); n];
    if let (Some(home), Some(top)) = (&home, &top) {
        let mut done: Vec<&str> = Vec::new();
        for i in 0..n {
            let kind = ctx.kinds[i].id.as_str();
            if done.contains(&kind) {
                continue;
            }
            done.push(kind);
            let same: Vec<usize> = (i..n).filter(|&j| ctx.kinds[j].id == kind).collect();
            let trees: Vec<&Path> = same
                .iter()
                .filter_map(|&j| worktrees[j].as_deref())
                .collect();
            let env = trust_worktree(kind, home, top, &trees);
            for &j in same.iter().filter(|&&j| worktrees[j].is_some()) {
                trust[j] = env.clone();
            }
        }
    }
    let mut tasks: Vec<Task> = Vec::new();
    for i in 0..n {
        let id = format!("{}-{}", ctx.batch, i + 1);
        let place = worktrees[i].as_deref().unwrap_or(&folder);
        let mut env = vec![("SOLACE_TASK_ID", id.clone())];
        env.extend(trust[i].iter().cloned());
        let opened = open_pane(app, Some(ctx.lead), None, Some(&id), Some(place), &env);
        let (pane, error) = match opened {
            Ok(pane) => (Some(pane), None),
            Err(err) => (None, Some(err)),
        };
        tasks.push(Task {
            id,
            title: specs[i].title.trim().to_string(),
            prompt: specs[i].prompt.clone(),
            kind: ctx.kinds[i].id.as_str(),
            pane,
            branch: branches[i].clone(),
            worktree: worktrees[i].clone(),
            base: bases[i].clone(),
            status: if error.is_some() {
                TaskStatus::Failed
            } else {
                TaskStatus::Starting
            },
            summary: None,
            error,
            since: now_ms(),
            checks: None,
            conflicts: Vec::new(),
            outbox: Vec::new(),
            question: None,
            attempt: 1,
            limited: false,
            seen: None,
            gone: false,
        });
    }

    let reply = json!({
        "batch": ctx.batch,
        "base": base,
        "warnings": warnings,
        "next": "End your turn; Solace types a notice into this pane when a worker asks something, stops, runs out of usage, or when every task has finished.",
        "tasks": tasks.iter().map(|t| json!({
            "id": t.id, "title": t.title, "kind": t.kind, "pane": t.pane,
            "branch": t.branch, "worktree": t.worktree.as_deref().map(shown), "error": t.error,
        })).collect::<Vec<_>>(),
    });
    let top_text = top.as_deref().map(shown);
    let prompts: Vec<(String, Option<PaneId>, PathBuf, String)> = tasks
        .iter()
        .zip(&specs)
        .map(|(t, spec)| {
            let place = t.worktree.clone().unwrap_or_else(|| folder.clone());
            let folder = t.worktree.as_deref().map(shown);
            let tree = match (&t.branch, &folder, &top_text) {
                (Some(branch), Some(folder), Some(top)) => Some(Tree {
                    branch,
                    folder,
                    top,
                }),
                _ => None,
            };
            (
                t.id.clone(),
                t.pane,
                place,
                worker_prompt(&t.id, spec, tree),
            )
        })
        .collect();
    // A task whose pane couldn't open is already stopped: the board offers to retry it.
    let mut events = Vec::new();
    for t in tasks.iter().filter(|t| t.status == TaskStatus::Failed) {
        record(&mut events, Some(t), EventKind::Failed, t.error.clone());
    }
    with_state(app, |s| {
        s.batches.push(Batch {
            id: ctx.batch.clone(),
            lead: Some(ctx.lead),
            top,
            wsl: ctx.wsl,
            folder,
            base,
            created: now_ms(),
            tasks,
            told: Vec::new(),
            events,
            held: false,
            lead_seen: None,
        });
        emit(app, s);
    });

    // Each worker starts on its own thread: a folder-trust dialog in one must not hold up the rest.
    for ((id, pane, place, prompt), def) in prompts.into_iter().zip(ctx.kinds) {
        if let Some(pane) = pane {
            spawn_worker(app, id, pane, def, place, prompt);
        }
    }
    Ok(reply)
}

/// Starts the agent in a task's fresh pane on its own thread and marks the task running (or failed).
fn spawn_worker(
    app: &AppHandle,
    id: String,
    pane: PaneId,
    def: &'static AgentDef,
    dir: PathBuf,
    prompt: String,
) {
    let app = app.clone();
    thread::spawn(move || {
        // Only while the task still waits for its prompt: a task that finished, failed or
        // was cleaned up must never get anything typed.
        let live = |s: &AppState| {
            s.batches
                .iter()
                .flat_map(|b| &b.tasks)
                .any(|t| t.id == id && t.pane == Some(pane) && t.status == TaskStatus::Starting)
        };
        let outcome = launch(&app, pane, def, &dir, &prompt, READY_WITHIN, true, &live);
        // A pane the user closed meanwhile leaves the task reading as closed, not failed.
        if matches!(outcome, Ok(Launched::Gone))
            || with_state(&app, |s| s.session.pane_root(pane).is_none())
        {
            modify(&app, &id, |t, events| {
                // Closed before its agent was ever seen: observe can't tell, so say it here.
                if t.status == TaskStatus::Starting && t.pane == Some(pane) {
                    record(events, Some(t), EventKind::Closed, None);
                }
            });
            return;
        }
        modify(&app, &id, |t, events| {
            // A worker that reported before the prompt call returned keeps its result.
            if t.status != TaskStatus::Starting || t.pane != Some(pane) {
                return;
            }
            t.since = now_ms();
            let failure = match outcome {
                Ok(Launched::Sent) => None,
                Ok(Launched::Blocked | Launched::TimedOut | Launched::Gone) => {
                    Some("the agent did not become ready".to_string())
                }
                Err(err) => Some(err),
            };
            match failure {
                None => {
                    t.status = TaskStatus::Running;
                    record(events, Some(t), EventKind::Started, None);
                }
                Some(err) => {
                    t.status = TaskStatus::Failed;
                    t.error = Some(err.clone());
                    record(events, Some(t), EventKind::Failed, Some(err));
                }
            }
        });
    });
}

fn rel_of(top: &Path, worktree: &Path) -> Option<String> {
    let rel = worktree.strip_prefix(top).ok()?;
    Some(rel.to_string_lossy().replace('\\', "/"))
}

/// A worker's report. Its work must be committed: the lead merges from the branch.
pub fn done(
    app: &AppHandle,
    task: &str,
    pane: Option<PaneId>,
    summary: &str,
    failed: bool,
    no_changes: bool,
) -> Result {
    let (worktree, branch, top, base, wsl) = with_state(app, |s| {
        let (batch, found) = s
            .batches
            .iter()
            .find_map(|b| Some((b, b.tasks.iter().find(|t| t.id == task)?)))
            .ok_or_else(|| format!("unknown task {task:?}"))?;
        if pane.is_some() && pane != found.pane {
            return Err(format!("task {task} belongs to another pane"));
        }
        if found.status == TaskStatus::Checking {
            return Err("the checks of your last report are still running: end your turn; Solace tells you if they fail".into());
        }
        Ok((
            found.worktree.clone(),
            found.branch.clone(),
            batch.top.clone(),
            found.base.clone(),
            batch.wsl,
        ))
    })?;
    // If git itself fails the report is let through: losing it would be worse.
    if !failed && let Some(dir) = &worktree {
        let name = branch.as_deref().unwrap_or("your branch");
        if git::is_dirty(dir, wsl).unwrap_or(false) {
            return Err(format!(
                "you have uncommitted changes: commit them on {name} first, then run solace task done again"
            ));
        }
        if !no_changes
            && let (Some(top), Some(base), Some(branch)) = (&top, &base, &branch)
            && git::commits_since(top, base, branch, wsl) == Ok(0)
        {
            return Err(format!(
                "no commits on {name}: commit your work, or use --no-changes if there was nothing to fix, or --failed"
            ));
        }
    }
    // shortcut: checks run on Windows/macOS/Linux folders only; under WSL they would need the distro's toolchain.
    let checking = match (&worktree, &top) {
        (Some(dir), Some(top)) if !failed && !wsl => {
            Some((dir.clone(), top.clone(), check_commands(dir, top)))
        }
        _ => None,
    }
    .filter(|(_, _, commands)| !commands.is_empty());
    let summary: String = summary.chars().take(SUMMARY_MAX).collect();
    let Some((dir, top, commands)) = checking else {
        modify(app, task, |t, events| {
            t.status = if failed {
                TaskStatus::Failed
            } else {
                TaskStatus::Done
            };
            t.summary = Some(summary);
            t.question = None;
            t.error = failed.then(|| "the agent reported it could not finish".to_string());
            t.since = now_ms();
            t.checks = None;
            let kind = if failed {
                EventKind::Failed
            } else {
                EventKind::Done
            };
            record(events, Some(t), kind, None);
        });
        return Ok(json!({ "task": task, "status": if failed { "failed" } else { "done" } }));
    };
    // The worker's shell tool gives up after a couple of minutes, so the checks run on their own
    // thread and a failure is typed into the worker's pane.
    modify(app, task, |t, events| {
        t.status = TaskStatus::Checking;
        t.summary = Some(summary);
        t.question = None;
        t.error = None;
        t.since = now_ms();
        t.checks = None;
        record(events, Some(t), EventKind::Checking, None);
    });
    let (app, id, shown_commands) = (app.clone(), task.to_string(), commands.clone());
    thread::spawn(move || {
        let outcome = run_checks(&dir, &top, &commands);
        modify(&app, &id, |t, events| {
            // The pane may have been cleaned up or the task retried meanwhile.
            if t.status != TaskStatus::Checking {
                return;
            }
            t.since = now_ms();
            match outcome {
                Ok(()) => {
                    t.status = TaskStatus::Done;
                    t.checks = Some(true);
                    record(events, Some(t), EventKind::Done, None);
                }
                Err(err) => {
                    let first = err.lines().next().unwrap_or_default().to_string();
                    t.status = TaskStatus::Running;
                    t.checks = Some(false);
                    // Its report no longer holds; a later stop must not quote it as the reason.
                    t.summary = None;
                    t.error = Some(first.clone());
                    t.outbox.push(format!("[Solace] {err}"));
                    record(events, Some(t), EventKind::ChecksFailed, Some(first));
                }
            }
        });
    });
    Ok(json!({
        "task": task, "status": "checking", "checks": shown_commands,
        "next": "Solace is running the project's checks. End your turn now: if one fails, Solace types the error into this pane; if they pass, the task is done.",
    }))
}

/// One check may take this long (a first build in a fresh worktree is slow).
const CHECK_WITHIN: Duration = Duration::from_secs(15 * 60);

/// What must pass in the worktree before a task counts as done.
fn check_commands(dir: &Path, top: &Path) -> Vec<String> {
    let local = |f: &str| std::fs::read_to_string(top.join(".solace").join(f)).ok();
    let tree = |f: &str| std::fs::read_to_string(dir.join(f)).ok();
    solace_core::tasks::checks(local, tree)
}

/// The commands in the worktree; the first failure is the error the worker sees.
fn run_checks(dir: &Path, top: &Path, commands: &[String]) -> Result<()> {
    // Worktrees share the repository's build folder instead of each building from scratch.
    let env: Vec<(&str, String)> = match std::env::var_os("CARGO_TARGET_DIR") {
        None => vec![("CARGO_TARGET_DIR", top.join("target").display().to_string())],
        Some(_) => Vec::new(),
    };
    for command in commands {
        let outcome = solace_infra::checks::run(dir, command, &env, CHECK_WITHIN);
        if !outcome.ok {
            return Err(format!(
                "checks failed: `{command}`\n{}\n\nFix it, commit, and run solace task done again. If the failure has nothing to do with your task, report it with --failed and say why. (Checks come from .solace/checks.toml, or the project's test, lint and typecheck scripts.)",
                outcome.output
            ));
        }
    }
    Ok(())
}

/// A task the conflict watcher looks at: (id, worktree, base commit, branch).
type Watched = (String, PathBuf, String, String);

/// Every so often: which tasks of a batch changed the same files. Runs git outside the lock.
pub fn watch_conflicts(app: AppHandle) {
    const EVERY: Duration = Duration::from_secs(20);
    loop {
        thread::sleep(EVERY);
        let batches: Vec<(String, PathBuf, bool, Vec<Watched>)> = with_state(&app, |s| {
            s.batches
                .iter()
                .filter_map(|b| {
                    let tasks: Vec<_> = b
                        .tasks
                        .iter()
                        .filter(|t| status_of(s, t) != TaskStatus::Closed)
                        .filter_map(|t| {
                            Some((
                                t.id.clone(),
                                t.worktree.clone()?,
                                t.base.clone()?,
                                t.branch.clone()?,
                            ))
                        })
                        .collect();
                    Some((b.id.clone(), b.top.clone()?, b.wsl, tasks))
                })
                .filter(|(_, _, _, tasks)| tasks.len() > 1)
                .collect()
        });
        for (batch, top, wsl, tasks) in batches {
            let changes: Vec<(String, Vec<String>)> = tasks
                .iter()
                .filter_map(|(id, dir, base, branch)| {
                    Some((
                        id.clone(),
                        git::changed_files(&top, dir, base, branch, wsl).ok()?,
                    ))
                })
                .collect();
            let found = solace_core::tasks::overlaps(&changes);
            let new = with_state(&app, |s| {
                let Some(b) = s.batches.iter_mut().find(|b| b.id == batch) else {
                    return Vec::new();
                };
                let mut new = Vec::new();
                for t in &mut b.tasks {
                    let conflicts: Vec<Conflict> = found
                        .iter()
                        .filter_map(|(a, other, files)| {
                            let task = if *a == t.id {
                                other
                            } else if *other == t.id {
                                a
                            } else {
                                return None;
                            };
                            Some(Conflict {
                                task: task.clone(),
                                files: files.clone(),
                            })
                        })
                        .collect();
                    for c in &conflicts {
                        if !t.conflicts.iter().any(|old| old.task == c.task) && t.id < c.task {
                            new.push((t.id.clone(), c.clone()));
                        }
                    }
                    t.conflicts = conflicts;
                }
                emit(&app, s);
                new
            });
            for (task, c) in new {
                notify_conflict(&app, &task, &c);
            }
        }
    }
}

/// A toast the first time two tasks touch the same file, while there is still time to steer.
fn notify_conflict(app: &AppHandle, task: &str, c: &Conflict) {
    use tauri_plugin_notification::NotificationExt;
    let spanish = with_state(app, |s| s.locale.starts_with("es"));
    let file = c.files.first().map(String::as_str).unwrap_or_default();
    let more = c.files.len().saturating_sub(1);
    let (title, body) = if spanish {
        (
            format!("Las tareas {task} y {} tocan los mismos archivos", c.task),
            if more > 0 {
                format!("{file} y {more} más")
            } else {
                file.to_string()
            },
        )
    } else {
        (
            format!("Tasks {task} and {} change the same files", c.task),
            if more > 0 {
                format!("{file} and {more} more")
            } else {
                file.to_string()
            },
        )
    };
    let _ = app.notification().builder().title(title).body(body).show();
}

pub fn wait(
    app: &AppHandle,
    batch: Option<String>,
    from: Option<PaneId>,
    timeout: Duration,
) -> Result {
    let id = with_state(app, |s| match batch {
        Some(id) if s.batches.iter().any(|b| b.id == id) => Ok(id),
        Some(id) => Err(format!("no batch {id:?}")),
        None => s
            .batches
            .iter()
            .rev()
            .find(|b| from.is_some() && b.lead == from)
            .map(|b| b.id.clone())
            .ok_or_else(|| "no tasks were started from this pane".to_string()),
    })?;
    // A batch cleaned up meanwhile counts as finished.
    let finished = wait_until(timeout, || {
        with_state(app, |s| {
            s.batches
                .iter()
                .find(|b| b.id == id)
                .is_none_or(|b| b.tasks.iter().all(|t| status_of(s, t).finished()))
        })
    });
    with_state(app, |s| {
        // Only the lead's own wait counts as the notice; a worker's `tasks list` must not eat it.
        if finished
            && let Some(b) = s
                .batches
                .iter_mut()
                .find(|b| b.id == id && from.is_some() && b.lead == from)
            && !b.told.iter().any(|k| k == "all")
        {
            b.told.push("all".into());
        }
        let batch = s
            .batches
            .iter()
            .find(|b| b.id == id)
            .ok_or_else(|| format!("batch {id:?} was cleaned up"))?;
        let view = batch_view(s, batch);
        let ids: Vec<String> = batch.tasks.iter().map(|t| t.id.clone()).collect();
        let pairs: Vec<(String, String, Vec<String>)> = batch
            .tasks
            .iter()
            .flat_map(|t| {
                t.conflicts
                    .iter()
                    .filter(|c| t.id < c.task)
                    .map(|c| (t.id.clone(), c.task.clone(), c.files.clone()))
            })
            .collect();
        Ok(json!({
            "batch": id, "base": view.base, "timedOut": !finished, "tasks": view.tasks,
            "mergeOrder": solace_core::tasks::merge_order(&ids, &pairs),
        }))
    })
}

/// Closes the batch's panes and removes its worktrees. Without `force` git refuses a worktree
/// with uncommitted changes, which is the guard against losing work. Branches are never deleted.
/// The panes a clean-up may close: each task's recorded pane while it still has a shell (pane ids
/// are never reused, and the name is dropped when its agent quits, so it can't be required), and
/// never the lead or the pane that asked.
fn closable(
    tasks: &[(String, Option<PaneId>)],
    alive: impl Fn(PaneId) -> bool,
    protected: &[Option<PaneId>],
) -> Vec<PaneId> {
    tasks
        .iter()
        .filter_map(|(_, pane)| {
            let pane = (*pane)?;
            (alive(pane) && !protected.contains(&Some(pane))).then_some(pane)
        })
        .collect()
}

/// Kills what runs in the panes, closes them and waits for their processes to let go of the files.
fn stop_panes(app: &AppHandle, panes: Vec<PaneId>) {
    let shells: Vec<u32> = with_state(app, |s| {
        panes.iter().filter_map(|p| s.ptys.get(p)?.pid()).collect()
    });
    // Before the panes close: a killed shell leaves its children (node, ...) holding the worktree
    // as their cwd, and they can no longer be traced to the pane. shortcut: processes left by a
    // worker pane the user closed earlier can't be traced, so they can still block this.
    let pids: Vec<u32> = shells
        .into_iter()
        .flat_map(solace_infra::processes::kill_tree)
        .collect();
    for pane in panes {
        close(app, pane);
    }
    // Windows won't delete a folder while a process still holds it.
    wait_until(EXIT_WITHIN, || !solace_infra::system::any_alive(&pids));
}

pub fn clean(app: &AppHandle, batch: &str, force: bool, from: Option<PaneId>) -> Result {
    let (top, wsl, items, panes) = with_state(app, |s| {
        let b = s
            .batches
            .iter()
            .find(|b| b.id == batch)
            .ok_or_else(|| format!("no batch {batch:?}"))?;
        if !force
            && let Some(t) = b.tasks.iter().find(|t| {
                matches!(
                    status_of(s, t),
                    TaskStatus::Starting | TaskStatus::Running | TaskStatus::Checking
                )
            })
        {
            return Err(format!(
                "task {} is still running: wait for it with solace tasks wait",
                t.id
            ));
        }
        let items: Vec<(String, Option<PaneId>, Option<String>)> = b
            .tasks
            .iter()
            .map(|t| {
                let rel = b
                    .top
                    .as_deref()
                    .zip(t.worktree.as_deref())
                    .and_then(|(top, wt)| rel_of(top, wt));
                (t.id.clone(), t.pane, rel)
            })
            .collect();
        let owned: Vec<(String, Option<PaneId>)> =
            b.tasks.iter().map(|t| (t.id.clone(), t.pane)).collect();
        let panes = closable(&owned, |p| s.ptys.contains_key(&p), &[b.lead, from]);
        Ok::<_, String>((b.top.clone(), b.wsl, items, panes))
    })?;
    // Before anything is closed: a worktree with unsaved work must not lose its pane either.
    if !force && let Some(top) = &top {
        for (id, _, rel) in &items {
            if let Some(rel) = rel
                && git::is_dirty(&top.join(rel), wsl).unwrap_or(false)
            {
                return Err(format!(
                    "task {id} has uncommitted changes in its worktree: commit or discard them first"
                ));
            }
        }
    }
    stop_panes(app, panes);
    let (mut removed, mut failed) = (Vec::new(), Vec::new());
    for (id, _, rel) in items {
        match (&top, rel) {
            (Some(top), Some(rel)) => match git::worktree_remove_retrying(top, &rel, force, wsl) {
                Ok(()) => removed.push(id),
                Err(err) => {
                    failed.push(json!({ "task": id, "busy": git::is_locked(&err), "error": err }))
                }
            },
            _ => removed.push(id),
        }
    }
    with_state(app, |s| {
        if failed.is_empty() {
            s.batches.retain(|b| b.id != batch);
        } else if let Some(b) = s.batches.iter_mut().find(|b| b.id == batch) {
            // A second try must not go after the worktrees that are already gone.
            for t in b.tasks.iter_mut().filter(|t| removed.contains(&t.id)) {
                t.worktree = None;
            }
        }
        emit(app, s);
    });
    Ok(json!({ "batch": batch, "removed": removed, "failed": failed }))
}

/// A worker's question for the lead or the user. The worker ends its turn; the answer is typed
/// into its pane (see `reply`).
pub fn ask(app: &AppHandle, task: &str, pane: Option<PaneId>, question: &str) -> Result {
    let question: String = question.trim().chars().take(QUESTION_MAX).collect();
    if question.is_empty() {
        return Err("the question is empty".into());
    }
    modify(app, task, |t, events| {
        if pane.is_some() && pane != t.pane {
            return Err(format!("task {task} belongs to another pane"));
        }
        if t.status.finished() {
            return Err(format!(
                "task {task} is finished: nobody is waiting for an answer"
            ));
        }
        record(events, Some(t), EventKind::Asked, Some(question.clone()));
        t.question = Some(question);
        Ok(())
    })
    .ok_or_else(|| format!("unknown task {task:?}"))??;
    Ok(json!({
        "task": task, "asked": true,
        "next": "End your turn now. Solace types the answer into this pane when the lead or the user replies.",
    }))
}

/// The answer to a worker's question, queued for its pane (typed once its agent is idle).
pub fn reply(app: &AppHandle, task: &str, text: &str, by_user: bool) -> Result {
    let text: String = text.trim().chars().take(SUMMARY_MAX).collect();
    if text.is_empty() {
        return Err("the answer is empty".into());
    }
    modify(app, task, |t, events| {
        if t.status.finished() || t.pane.is_none() {
            return Err(format!(
                "task {task} is finished or has no pane to answer in"
            ));
        }
        t.question = None;
        let who = if by_user { "the user" } else { "the lead" };
        t.outbox.push(format!("[Solace] Answer from {who}: {text}"));
        record(events, Some(t), EventKind::Replied, Some(text));
        Ok(())
    })
    .ok_or_else(|| format!("unknown task {task:?}"))??;
    Ok(json!({ "task": task, "queued": true }))
}

#[tauri::command(async)]
pub fn task_reply(app: AppHandle, task: String, text: String) -> Result {
    reply(&app, &task, &text, true)
}

/// What `retry` reads from the task before it touches anything.
struct Redo {
    previous: &'static str,
    attempt: u32,
    why: String,
    spec: TaskSpec,
    branch: Option<String>,
    worktree: Option<PathBuf>,
    base: Option<String>,
    top: Option<PathBuf>,
    folder: PathBuf,
    old_pane: Option<PaneId>,
    lead: Option<PaneId>,
    open_from: Option<PaneId>,
    wsl: bool,
    def: &'static AgentDef,
}

/// Continues a stopped task: its pane is closed and a new one opens in the same worktree with
/// another CLI (or the same one), told what the last attempt left behind.
pub fn retry(app: &AppHandle, task: &str, kind: Option<&str>, from: Option<PaneId>) -> Result {
    let r = with_state(app, |s| {
        let (b, t) = s
            .batches
            .iter()
            .find_map(|b| Some((b, b.tasks.iter().find(|t| t.id == task)?)))
            .ok_or_else(|| format!("unknown task {task:?}"))?;
        match status_of(s, t) {
            TaskStatus::Starting | TaskStatus::Checking => {
                return Err("wait: the task is still starting/being checked".to_string());
            }
            TaskStatus::Done => {
                return Err(format!(
                    "task {task} is done: to have another CLI look at it, run solace tasks review"
                ));
            }
            // Its worker is making progress: killing it would throw that away.
            TaskStatus::Running if !t.limited => {
                return Err(format!(
                    "task {task} is still running: retry is for a task that stopped or ran out of usage; to steer it, use solace agent prompt {task}"
                ));
            }
            _ => {}
        }
        // Without its worktree the new agent would work in the user's own checkout.
        if b.top.is_some() && !t.worktree.as_deref().is_some_and(Path::is_dir) {
            return Err(format!(
                "task {task} has no worktree any more (it was cleaned up): start it again with solace tasks start"
            ));
        }
        let alive = |p: &PaneId| s.session.pane_root(*p).is_some();
        let lead_agent = from
            .or(b.lead)
            .and_then(|p| agent_in(s, p))
            .map(|(id, _)| id);
        let lead_kind = lead_agent.unwrap_or("claude");
        let trusted = |k: &str| b.wsl || lead_agent == Some(k);
        let def = match kind {
            None | Some("auto") => {
                let auto = auto_kind(s, lead_kind, &installed_metered(b.wsl), &[t.kind])
                    .ok_or("no other installed CLI to retry with; name one with --kind")?;
                agent_def(auto, trusted(auto))?
            }
            Some(want) => agent_def(want, trusted(want))?,
        };
        Ok(Redo {
            previous: t.kind,
            attempt: t.attempt,
            why: why_stopped(t),
            spec: TaskSpec {
                title: t.title.clone(),
                prompt: t.prompt.clone(),
                kind: None,
                base: None,
            },
            branch: t.branch.clone(),
            worktree: t.worktree.clone(),
            base: t.base.clone(),
            top: b.top.clone(),
            folder: b.folder.clone(),
            old_pane: t.pane,
            lead: b.lead,
            open_from: [from, b.lead].into_iter().flatten().find(alive),
            wsl: b.wsl,
            def,
        })
    })?;
    let place = r.worktree.clone().unwrap_or_else(|| r.folder.clone());
    let mut env = vec![("SOLACE_TASK_ID", task.to_string())];
    let home = if r.wsl {
        None
    } else {
        crate::settings::home().ok()
    };
    if let (Some(home), Some(top), Some(tree)) = (&home, &r.top, &r.worktree) {
        env.extend(trust_worktree(
            r.def.id.as_str(),
            home,
            top,
            &[tree.as_path()],
        ));
    }
    // Unnamed first: the old pane still holds the task's name, and the task must never read as
    // closed in between (the lead would be told it stopped).
    let pane = open_pane(app, r.open_from, None, None, Some(&place), &env)?;
    let attempt = r.attempt + 1;
    let swapped = modify(app, task, |t, events| {
        if t.attempt != r.attempt {
            return Err(format!("task {task} was retried meanwhile"));
        }
        let previous = std::mem::replace(&mut t.kind, r.def.id.as_str());
        t.pane = Some(pane);
        t.status = TaskStatus::Starting;
        t.attempt = attempt;
        t.summary = None;
        t.error = None;
        t.checks = None;
        t.question = None;
        t.outbox.clear();
        t.limited = false;
        t.gone = false;
        t.seen = None;
        t.since = now_ms();
        record(
            events,
            Some(t),
            EventKind::Retried,
            Some(previous.to_string()),
        );
        Ok(())
    })
    .ok_or_else(|| format!("unknown task {task:?}"))?;
    if let Err(err) = swapped {
        close(app, pane);
        return Err(err);
    }
    let old = with_state(app, |s| {
        closable(
            &[(task.to_string(), r.old_pane)],
            |p| s.ptys.contains_key(&p),
            &[r.lead, from],
        )
    });
    stop_panes(app, old);
    with_state(app, |s| {
        if !s.names.values().any(|n| n == task) {
            s.names.insert(pane, task.to_string());
        }
    });
    let (folder, top) = (
        r.worktree.as_deref().map(shown),
        r.top.as_deref().map(shown),
    );
    let tree = match (&r.branch, &folder, &top) {
        (Some(branch), Some(folder), Some(top)) => Some(Tree {
            branch,
            folder,
            top,
        }),
        _ => None,
    };
    let prompt = worker_prompt(task, &r.spec, tree)
        + &retry_note(attempt, r.previous, &r.why, r.base.as_deref());
    spawn_worker(app, task.to_string(), pane, r.def, place, prompt);
    Ok(json!({
        "task": task, "kind": r.def.id, "pane": pane, "attempt": attempt,
        "next": "End your turn; Solace tells you when it reports or needs you.",
    }))
}

#[tauri::command(async)]
pub fn tasks_retry(app: AppHandle, task: String, kind: Option<String>) -> Result {
    retry(&app, &task, kind.as_deref(), None)
}

/// A finished task another CLI will read: (task, title, its prompt, reviewer, branch, base).
struct Reviewable {
    id: String,
    title: String,
    prompt: String,
    reviewer: &'static str,
    branch: String,
    base: String,
}

/// Starts a batch of reviews: for each finished task of a batch with commits, another CLI reads
/// its branch in a worktree of its own and fixes what is wrong with small commits.
pub fn review(
    app: &AppHandle,
    batch: Option<&str>,
    kind: Option<&str>,
    from: Option<PaneId>,
) -> Result {
    let (batch_id, top, wsl, lead, found) = with_state(app, |s| {
        let b = match batch {
            Some(id) => s
                .batches
                .iter()
                .find(|b| b.id == id)
                .ok_or_else(|| format!("no batch {id:?}"))?,
            None => s
                .batches
                .iter()
                .rev()
                .find(|b| from.is_some() && b.lead == from)
                .or(s.batches.last())
                .ok_or("there are no tasks to review")?,
        };
        let top = b
            .top
            .clone()
            .ok_or("a review needs a git repository: this batch worked in a shared folder")?;
        let lead = [b.lead, from]
            .into_iter()
            .flatten()
            .find(|p| s.session.pane_root(*p).is_some());
        let lead_agent = lead.and_then(|p| agent_in(s, p)).map(|(id, _)| id);
        let lead_kind = lead_agent.unwrap_or("claude");
        let fixed = match kind {
            None | Some("auto") => None,
            Some(want) => Some(agent_def(want, b.wsl || lead_agent == Some(want))?),
        };
        let installed = if fixed.is_none() {
            installed_metered(b.wsl)
        } else {
            Vec::new()
        };
        let found: Vec<(String, std::result::Result<Reviewable, String>)> = b
            .tasks
            .iter()
            .map(|t| {
                let one = || {
                    let (Some(branch), Some(base), TaskStatus::Done) =
                        (&t.branch, &t.base, status_of(s, t))
                    else {
                        return Err("not done, or no branch".to_string());
                    };
                    let reviewer = match fixed {
                        Some(def) if def.id == t.kind => {
                            return Err("same CLI as the author".into());
                        }
                        Some(def) => def.id.as_str(),
                        None => auto_kind(s, lead_kind, &installed, &[t.kind])
                            .ok_or("no other installed CLI")?,
                    };
                    Ok(Reviewable {
                        id: t.id.clone(),
                        title: t.title.clone(),
                        prompt: t.prompt.clone(),
                        reviewer,
                        branch: branch.clone(),
                        base: base.clone(),
                    })
                };
                (t.id.clone(), one())
            })
            .collect();
        Ok::<_, String>((b.id.clone(), top, b.wsl, lead, found))
    })?;
    // Git runs without the state lock.
    let mut skipped: Vec<(String, String)> = Vec::new();
    let mut reviews: Vec<Reviewable> = Vec::new();
    for (id, one) in found {
        match one {
            Err(why) => skipped.push((id, why)),
            Ok(r) => match git::commits_since(&top, &r.base, &r.branch, wsl) {
                Ok(0) => skipped.push((id, "no commits".into())),
                Err(err) => skipped.push((id, err)),
                Ok(_) => reviews.push(r),
            },
        }
    }
    if reviews.is_empty() {
        let why: Vec<String> = skipped.iter().map(|(id, w)| format!("{id}: {w}")).collect();
        return Err(format!("nothing to review ({})", why.join("; ")));
    }
    let specs: Vec<TaskSpec> = reviews
        .iter()
        .map(|r| TaskSpec {
            title: format!("Review: {}", r.title),
            prompt: review_prompt(&r.title, &r.prompt, &r.base),
            kind: Some(r.reviewer.to_string()),
            base: Some(r.branch.clone()),
        })
        .collect();
    let mut reply = start(app, lead, Some(top), None, false, specs)?;
    let new_batch = reply["batch"].as_str().unwrap_or_default().to_string();
    let started: Vec<Value> = reply["tasks"].as_array().cloned().unwrap_or_default();
    reply["reviews"] = reviews
        .iter()
        .zip(&started)
        .map(|(r, t)| json!({ "task": r.id, "review": t["id"], "kind": r.reviewer }))
        .collect();
    reply["skipped"] = skipped
        .iter()
        .map(|(task, reason)| json!({ "task": task, "reason": reason }))
        .collect();
    with_state(app, |s| {
        if let Some(b) = s.batches.iter_mut().find(|b| b.id == batch_id) {
            record(&mut b.events, None, EventKind::Review, Some(new_batch));
        }
        emit(app, s);
    });
    Ok(reply)
}

#[tauri::command(async)]
pub fn tasks_review(app: AppHandle, batch: String) -> Result {
    review(&app, Some(&batch), None, None)
}

/// Removes the worktree folders under `.solace/worktrees` that no task owns any more (a crash or
/// an earlier session left them). Branches are kept; without `force` git refuses dirty ones.
pub fn clean_orphans(app: &AppHandle, from: Option<PaneId>, force: bool) -> Result {
    let (root, wsl, owned) = with_state(app, |s| {
        let pane = from
            .or_else(|| focused_pane(s))
            .ok_or("no pane to look from")?;
        let root = s
            .session
            .pane_root(pane)
            .ok_or("unknown pane")?
            .to_path_buf();
        let owned: Vec<PathBuf> = s
            .batches
            .iter()
            .flat_map(|b| &b.tasks)
            .filter_map(|t| t.worktree.clone())
            .collect();
        Ok::<_, String>((root, is_wsl(s), owned))
    })?;
    let top = git::toplevel(&root, wsl)?.ok_or("this folder is not a git repository")?;
    let canon = |p: &Path| std::fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
    let owned: Vec<PathBuf> = owned.iter().map(|p| canon(p)).collect();
    let (mut removed, mut failed) = (Vec::new(), Vec::new());
    let listing = std::fs::read_dir(top.join(".solace/worktrees"));
    for entry in listing.into_iter().flatten().flatten() {
        let dir = entry.path();
        if !dir.is_dir() || owned.contains(&canon(&dir)) {
            continue;
        }
        let rel = format!(".solace/worktrees/{}", entry.file_name().to_string_lossy());
        // shortcut: a batch still being started has its worktrees on disk before it is in memory;
        // anything this fresh is left alone rather than tracked through the start.
        let fresh = entry
            .metadata()
            .and_then(|m| m.modified())
            .is_ok_and(|at| at.elapsed().is_ok_and(|age| age < ORPHAN_MIN_AGE));
        let outcome = if fresh {
            Err("changed less than a minute ago: it may belong to a batch that is starting; try again in a minute".to_string())
        } else {
            // Only a folder git says is no worktree is deleted outright: a registered one goes
            // through git, which refuses uncommitted work without --force, and a git error stops.
            match git::worktree_registered(&top, &dir, wsl) {
                Ok(true) => git::worktree_remove_retrying(&top, &rel, force, wsl),
                Ok(false) => git::remove_leftover(&top, &dir, &git::REMOVE_BACKOFF),
                Err(err) => Err(err),
            }
        };
        match outcome {
            Ok(()) => removed.push(rel),
            Err(err) => {
                failed.push(json!({ "worktree": rel, "busy": git::is_locked(&err), "error": err }))
            }
        }
    }
    let _ = git::worktree_prune(&top, wsl);
    Ok(json!({ "removed": removed, "failed": failed }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clean_up_closes_only_the_panes_its_tasks_created() {
        let tasks = vec![
            ("b1-1".to_string(), Some(PaneId(12))),
            ("b1-2".to_string(), Some(PaneId(13))),
            ("b1-3".to_string(), Some(PaneId(14))),
            ("b1-4".to_string(), None),
        ];
        // 12's agent quit (its name is gone) but its shell lives on; 13 has no shell any more.
        let alive = |p: PaneId| p != PaneId(13);
        // 14 is also the caller: never closed.
        let closed = closable(&tasks, alive, &[Some(PaneId(1)), Some(PaneId(14))]);
        assert_eq!(closed, vec![PaneId(12)]);
    }
}
