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
    TaskSpec, TaskStatus, Tree, Wake, batch_id, branch, ended_line, pick_kind, untold, validate,
    wake, wake_line, wake_text, worker_prompt,
};
use solace_core::terminals::PaneId;
use solace_infra::git;
use solace_infra::integrations::trust_worktree;
use tauri::{AppHandle, Emitter, State};

use crate::agents::agent_in;
use crate::orchestration::{
    Launched, close, focused_pane, launch, open_pane, wait_until, with_state,
};
use crate::usage::used_percent;
use crate::{AppState, Shared};

type Result<T = Value> = std::result::Result<T, String>;

/// A worker may sit on a folder-trust dialog for a while before the user gets to it.
const READY_WITHIN: Duration = Duration::from_secs(600);
const SUMMARY_MAX: usize = 4000;
/// A worker whose agent has been gone from its pane this long counts as closed.
const AGENT_GONE_AFTER: Duration = Duration::from_secs(20);
/// How long to wait for a closed pane's processes to let go of their worktree.
const EXIT_WITHIN: Duration = Duration::from_secs(5);

pub struct Batch {
    id: String,
    lead: Option<PaneId>,
    /// The repository's top folder; `None` when the workers share a plain folder.
    top: Option<PathBuf>,
    wsl: bool,
    base: Option<String>,
    created: u64,
    tasks: Vec<Task>,
    /// Keys of the facts the lead has been told (or needs no telling): see `facts`.
    told: Vec<String>,
    events: Vec<Event>,
    /// News for the lead is waiting behind the user's draft.
    held: bool,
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

// Asked, Replied, Limit, Retried and Review are recorded by the cross-agent commands that follow.
#[allow(dead_code)]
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
    let mut changed = false;
    for b in &mut s.batches {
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

/// What the lead should hear about a batch right now, keyed so each is told once: every task
/// finished, or else each worker that stopped without reporting.
fn facts(s: &AppState, b: &Batch) -> Vec<(String, String)> {
    if b.tasks.iter().all(|t| status_of(s, t).finished()) {
        let done = b
            .tasks
            .iter()
            .filter(|t| status_of(s, t) == TaskStatus::Done)
            .count();
        return vec![("all".into(), wake_line(&b.id, done, b.tasks.len()))];
    }
    b.tasks
        .iter()
        .filter(|t| matches!(status_of(s, t), TaskStatus::Failed | TaskStatus::Closed))
        .map(|t| {
            let line = |text: &Option<String>| {
                text.as_deref()
                    .and_then(|x| x.lines().find(|l| !l.trim().is_empty()))
                    .map(str::to_string)
            };
            let why = line(&t.summary)
                .or_else(|| line(&t.error))
                .unwrap_or_else(|| "its agent exited before reporting".into());
            (
                format!("end:{}", t.id),
                ended_line(&t.id, t.kind, &t.title, &why),
            )
        })
        .collect()
}

/// Whether the user may be mid-message in `pane`.
fn drafting(s: &AppState, pane: PaneId) -> bool {
    s.typed
        .get(&pane)
        .is_some_and(|(at, enter)| solace_core::tasks::drafting(at.elapsed(), *enter))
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
        match wake(state, drafting) {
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

/// The kind with the most room left among the agents that are installed and whose usage is read.
fn auto_kind(s: &AppState, lead: &'static str, wsl: bool) -> &'static str {
    let mut candidates: Vec<(&str, Option<f64>)> = Vec::new();
    for kind in ["claude", "codex"] {
        // Under WSL the agents live in the distro, where the Windows PATH can't tell.
        let installed = kind == lead
            || (!wsl
                && catalog()
                    .iter()
                    .find(|a| a.id == kind)
                    .and_then(AgentDef::command)
                    .is_some_and(solace_infra::system::on_path));
        if installed {
            candidates.push((kind, used_percent(s, kind)));
        }
    }
    if !candidates.iter().any(|c| c.0 == lead) {
        candidates.push((lead, used_percent(s, lead)));
    }
    let picked = pick_kind(lead, &candidates);
    candidates
        .iter()
        .find(|c| c.0 == picked)
        .map_or(lead, |c| c.0)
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
    let lead_kind = agent_in(s, lead).map_or("claude", |(id, _)| id);
    let wsl = s
        .settings
        .shell
        .as_ref()
        .and_then(|p| p.file_stem())
        .is_some_and(|stem| stem.eq_ignore_ascii_case("wsl"));
    let default = kind.unwrap_or(lead_kind);
    let mut kinds = Vec::new();
    for spec in specs {
        let want = spec.kind.as_deref().unwrap_or(default);
        let want = if want == "auto" {
            auto_kind(s, lead_kind, wsl)
        } else {
            want
        };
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
        if !wsl && !def.command().is_some_and(solace_infra::system::on_path) {
            return Err(format!(
                "{want} is not installed: its command {:?} is not on PATH",
                def.command().unwrap_or_default()
            ));
        }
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
    with_state(app, |s| {
        s.batches.push(Batch {
            id: ctx.batch.clone(),
            lead: Some(ctx.lead),
            top,
            wsl: ctx.wsl,
            base,
            created: now_ms(),
            tasks,
            told: Vec::new(),
            events: Vec::new(),
            held: false,
        });
        emit(app, s);
    });

    // Each worker starts on its own thread: a folder-trust dialog in one must not hold up the rest.
    for ((id, pane, place, prompt), def) in prompts.into_iter().zip(ctx.kinds) {
        let Some(pane) = pane else { continue };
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
            let outcome = launch(&app, pane, def, &place, &prompt, READY_WITHIN, true, &live);
            // A pane the user closed meanwhile leaves the task reading as closed, not failed.
            if matches!(outcome, Ok(Launched::Gone))
                || with_state(&app, |s| s.session.pane_root(pane).is_none())
            {
                return;
            }
            modify(&app, &id, |t, events| {
                // A worker that reported before the prompt call returned keeps its result.
                if t.status != TaskStatus::Starting {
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
    Ok(reply)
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
