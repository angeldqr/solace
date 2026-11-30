//! Parallel tasks: the pure rules for fanning a list of tasks out to worker agents, one git
//! worktree and one pane each.

use serde::{Deserialize, Serialize};

use std::time::Duration;

use crate::agents::AgentState;

/// Most workers one batch may start; more would make panes too small to read.
pub const MAX_TASKS: usize = 8;

/// One task from the lead agent: what to call it and what to tell the worker.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TaskSpec {
    pub title: String,
    pub prompt: String,
    /// Agent kind for this task; the batch's kind when absent.
    #[serde(default)]
    pub kind: Option<String>,
    /// A branch or commit the task's worktree starts from; HEAD when absent.
    #[serde(default)]
    pub base: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TaskStatus {
    Starting,
    Running,
    /// Reported done; the project's checks are running in the background.
    Checking,
    Done,
    Failed,
    /// Its pane went away before the worker reported.
    Closed,
}

impl TaskStatus {
    /// Nothing more will happen to the task.
    pub fn finished(self) -> bool {
        matches!(self, Self::Done | Self::Failed | Self::Closed)
    }
}

pub fn validate(tasks: &[TaskSpec]) -> Result<(), String> {
    if tasks.is_empty() {
        return Err("no tasks given".into());
    }
    if tasks.len() > MAX_TASKS {
        return Err(format!(
            "at most {MAX_TASKS} tasks at a time ({} given); start the rest in a second batch",
            tasks.len()
        ));
    }
    for (i, task) in tasks.iter().enumerate() {
        if task.title.trim().is_empty() || task.prompt.trim().is_empty() {
            return Err(format!("task {} needs a title and a prompt", i + 1));
        }
        // It ends up as a git argument, so nothing that could pass for an option or a range.
        if let Some(base) = &task.base
            && (base.is_empty()
                || base.starts_with('-')
                || base.contains("..")
                || base.chars().any(|c| c.is_whitespace() || c.is_control()))
        {
            return Err(format!("task {} has an invalid base {base:?}", i + 1));
        }
    }
    Ok(())
}

/// Lowercase ASCII words joined by '-', for branch names; accents are folded to their letter.
pub fn slug(title: &str) -> String {
    let mut out = String::new();
    let mut gap = false;
    for c in title.chars() {
        let c = fold(c).to_ascii_lowercase();
        if c.is_ascii_alphanumeric() {
            if gap && !out.is_empty() {
                out.push('-');
            }
            gap = false;
            out.push(c);
        } else {
            gap = true;
        }
    }
    out.truncate(30);
    let out = out.trim_end_matches('-');
    if out.is_empty() {
        "task".into()
    } else {
        out.into()
    }
}

fn fold(c: char) -> char {
    match c {
        'á' | 'à' | 'ä' | 'â' | 'ã' | 'Á' | 'À' | 'Ä' | 'Â' | 'Ã' => 'a',
        'é' | 'è' | 'ë' | 'ê' | 'É' | 'È' | 'Ë' | 'Ê' => 'e',
        'í' | 'ì' | 'ï' | 'î' | 'Í' | 'Ì' | 'Ï' | 'Î' => 'i',
        'ó' | 'ò' | 'ö' | 'ô' | 'õ' | 'Ó' | 'Ò' | 'Ö' | 'Ô' | 'Õ' => 'o',
        'ú' | 'ù' | 'ü' | 'û' | 'Ú' | 'Ù' | 'Ü' | 'Û' => 'u',
        'ñ' | 'Ñ' => 'n',
        'ç' | 'Ç' => 'c',
        c => c,
    }
}

/// "b" and the time in base 36: starts with a letter, so it can name an agent.
pub fn batch_id(unix_secs: u64) -> String {
    let mut n = unix_secs;
    let mut digits = Vec::new();
    while n > 0 {
        digits.push(char::from_digit((n % 36) as u32, 36).unwrap_or('0'));
        n /= 36;
    }
    let tail: String = digits.iter().rev().collect();
    format!("b{tail}")
}

pub fn branch(batch: &str, n: usize, title: &str) -> String {
    format!("solace/{batch}-{n}-{}", slug(title))
}

/// Where a worker's git worktree is: its branch, its folder and the repository's top folder
/// (all paths with forward slashes, as shown to the worker).
pub struct Tree<'a> {
    pub branch: &'a str,
    pub folder: &'a str,
    pub top: &'a str,
}

pub fn worker_prompt(id: &str, spec: &TaskSpec, tree: Option<Tree>) -> String {
    let place = match tree {
        Some(Tree { branch, folder, top }) => format!(
            "You work in your own git worktree on branch `{branch}`. Your folder is {folder}. Edit only inside it. \
             If the task mentions paths under {top}, use the same relative path inside your folder. \
             Commit your work there before you report. Don't push, merge or switch branches."
        ),
        None => "Other agents edit this folder at the same time. Change only what your task needs and don't commit.".into(),
    };
    format!(
        "You are Solace task {id}: \"{title}\". {place}\n\
         Before starting, check which skills can help: use relevant installed skills (~/.claude/skills, .claude/skills, ~/.agents/skills, .agents/skills). \
         You may search more with `npx -y skills find <keywords>`, but DO NOT install anything: list useful ones in your summary with their `npx skills add <source>` command.\n\
         Don't start other agents or Solace tasks.\n\
         When finished run: solace task done --summary '<what you did, files, how to verify>' (for a long summary or one with single quotes, write it to a file and use --summary-file <path>). \
         If you can't finish: add --failed and explain.\n\
         If you need a decision only the lead or the user can make, run solace task ask \"<question>\" and end your turn; the answer is typed into this pane.\n\n\
         Task:\n{prompt}",
        title = spec.title,
        prompt = spec.prompt,
    )
}

/// The kind with the most room left: lowest highest-used percentage. The lead's unknown usage
/// counts as 50 (it is running, so it works); another CLI with no reading at all may be installed
/// but never signed in, so it only wins when nothing known has room. A tie goes to the lead's own
/// kind, then to the first listed.
pub fn pick_kind(lead: &str, candidates: &[(&str, Option<f64>)]) -> String {
    let score = |c: &(&str, Option<f64>)| c.1.unwrap_or(if c.0 == lead { 50.0 } else { 99.0 });
    let best = candidates.iter().map(score).fold(f64::INFINITY, f64::min);
    candidates
        .iter()
        .filter(|c| score(c) == best)
        .map(|c| c.0)
        .find(|kind| *kind == lead)
        .or_else(|| candidates.iter().find(|c| score(c) == best).map(|c| c.0))
        .unwrap_or(lead)
        .to_string()
}

/// What a retried worker is told on top of its task: where the last attempt left off. `base` is the
/// commit the worktree started from, `None` in a shared folder (no commits to read).
pub fn retry_note(attempt: u32, previous: &str, why: &str, base: Option<&str>) -> String {
    let start = match base {
        Some(base) => format!(
            "Its commits are on your branch and any uncommitted changes are still in your folder. Start with git status and git log --oneline {base}..HEAD, keep what is good and finish the task."
        ),
        None => "Its changes are still in the folder. Look at what it left, keep what is good and finish the task.".into(),
    };
    format!(
        "\n\nThis is attempt {attempt}. The previous attempt, by {previous}, stopped: {}. {start}",
        why.trim_end_matches('.')
    )
}

/// The task a reviewer gets for another agent's finished branch (`base` is where that branch started).
pub fn review_prompt(title: &str, task: &str, base: &str) -> String {
    format!(
        "Review another agent's work on this branch. Its task was \"{title}\":\n{task}\n\nRead the commits since {base}: git log --oneline {base}..HEAD and git diff {base}..HEAD. Look for bugs, security problems, missing tests and anything that doesn't do what the task asked. Fix real problems with small commits on this branch and leave what works alone. Report with solace task done; if nothing needed fixing, add --no-changes."
    )
}

/// The commands that must pass before a task counts as done. `.solace/checks.toml` in the
/// repository (`commands = [...]`, an empty list turns checks off) wins; otherwise they are
/// guessed from the worktree: package.json scripts (typecheck, lint, test), Cargo.toml or a
/// pytest project. `local` reads the user's own `.solace` folder, `tree` the worktree.
pub fn checks(
    local: impl Fn(&str) -> Option<String>,
    tree: impl Fn(&str) -> Option<String>,
) -> Vec<String> {
    if let Some(text) = local("checks.toml")
        && let Ok(table) = text.parse::<toml::Table>()
        && let Some(list) = table.get("commands").and_then(toml::Value::as_array)
    {
        return list
            .iter()
            .filter_map(|c| c.as_str().map(str::trim).filter(|c| !c.is_empty()))
            .map(str::to_string)
            .collect();
    }
    if let Some(text) = tree("package.json")
        && let Ok(json) = serde_json::from_str::<serde_json::Value>(&text)
    {
        let runner = [
            ("pnpm-lock.yaml", "pnpm"),
            ("yarn.lock", "yarn"),
            ("bun.lock", "bun"),
            ("bun.lockb", "bun"),
        ]
        .iter()
        .find(|(lock, _)| tree(lock).is_some())
        .map_or("npm", |(_, runner)| runner);
        let scripts = json.get("scripts");
        return ["typecheck", "lint", "test"]
            .iter()
            .filter(|name| {
                scripts
                    .and_then(|s| s.get(**name))
                    .and_then(serde_json::Value::as_str)
                    // npm init's placeholder only fails.
                    .is_some_and(|s| !s.contains("no test specified"))
            })
            .map(|name| format!("{runner} run {name}"))
            .collect();
    }
    if tree("Cargo.toml").is_some() {
        return vec!["cargo test".into()];
    }
    if tree("pyproject.toml").is_some_and(|t| t.contains("pytest")) {
        return vec!["python -m pytest".into()];
    }
    Vec::new()
}

/// Files that more than one task changed: (task, other task, files), each pair once.
pub fn overlaps(changes: &[(String, Vec<String>)]) -> Vec<(String, String, Vec<String>)> {
    let mut out = Vec::new();
    for (i, (a, files_a)) in changes.iter().enumerate() {
        for (b, files_b) in &changes[i + 1..] {
            let mut shared: Vec<String> = files_a
                .iter()
                .filter(|f| files_b.contains(f))
                .cloned()
                .collect();
            shared.sort();
            shared.dedup();
            if !shared.is_empty() {
                out.push((a.clone(), b.clone(), shared));
            }
        }
    }
    out
}

/// A merge order that fuses the least entangled tasks first, so conflicts pile up at the end
/// where one person can sort them out once. Ties keep the tasks' own order.
pub fn merge_order(ids: &[String], overlaps: &[(String, String, Vec<String>)]) -> Vec<String> {
    let weight = |id: &String| -> usize {
        overlaps
            .iter()
            .filter(|(a, b, _)| a == id || b == id)
            .map(|(_, _, files)| files.len())
            .sum()
    };
    let mut order = ids.to_vec();
    order.sort_by_key(weight);
    order
}

/// What to do about telling the lead that its batch finished.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Wake {
    Now,
    /// The lead is busy or the user is typing to it; ask again later.
    Later,
    /// There is nobody to tell.
    Skip,
}

/// Whether a pane that last got input `since_last_input` ago may be mid-message: always within
/// 5 s, and for as long as the last input wasn't an Enter (a draft stays a draft until the user
/// sends or clears it, or a notice typed after it would be sent along with it).
pub fn drafting(since_last_input: Duration, ended_with_enter: bool) -> bool {
    since_last_input < Duration::from_secs(5) || !ended_with_enter
}

/// `lead` is the state of the agent in the lead's pane, `None` when there is none.
pub fn wake(lead: Option<AgentState>, drafting: bool) -> Wake {
    match lead {
        None => Wake::Skip,
        Some(AgentState::Idle) if !drafting => Wake::Now,
        Some(_) => Wake::Later,
    }
}

/// The facts not told yet. A fact that no longer holds is forgotten first, so one that comes back
/// later is news again. The caller adds to `told` what it really tells.
pub fn untold<'a>(
    facts: &'a [(String, String)],
    told: &mut Vec<String>,
) -> Vec<&'a (String, String)> {
    told.retain(|key| facts.iter().any(|(k, _)| k == key));
    facts.iter().filter(|(k, _)| !told.contains(k)).collect()
}

/// What is typed into the lead's pane for one or more notices.
pub fn wake_text(lines: &[&str]) -> String {
    match lines {
        [one] => format!("[Solace] {one}"),
        _ => {
            let list: Vec<String> = lines.iter().map(|l| format!("- {l}")).collect();
            format!("[Solace] {} updates:\n{}", lines.len(), list.join("\n"))
        }
    }
}

/// The notice for the lead when every task has finished.
pub fn wake_line(batch: &str, done: usize, total: usize) -> String {
    let rest = total.saturating_sub(done);
    let rest = if rest > 0 {
        format!(", {rest} failed or stopped")
    } else {
        String::new()
    };
    format!(
        "Every task of {batch} has finished: {done} of {total} done{rest}. Run solace tasks wait {batch} for summaries, branches and merge order; solace tasks review {batch} starts a cross review by other CLIs."
    )
}

/// The notice for the lead when a worker stopped before it could report.
pub fn ended_line(id: &str, kind: &str, title: &str, why: &str) -> String {
    format!(
        "Task {id} ({kind}, \"{title}\") stopped: {}. Its branch keeps any commits; to continue it with another CLI run: solace tasks retry {id} --kind auto",
        why.trim_end_matches('.')
    )
}

/// The notice for the lead when a worker asks a question only it or the user can answer.
pub fn asked_line(id: &str, kind: &str, title: &str, question: &str) -> String {
    format!(
        "Task {id} ({kind}, \"{title}\") asks: {question}\nAnswer with: solace task reply {id} \"<answer>\""
    )
}

/// The notice for the lead when a worker's CLI is out of usage. Solace moves nothing by itself.
pub fn limit_line(id: &str, kind_name: &str, title: &str, resets_in: Option<Duration>) -> String {
    let reset = resets_in.map_or(String::new(), |d| {
        let mins = d.as_secs() / 60;
        format!(", resets in {}h {}m", mins / 60, mins % 60)
    });
    format!(
        "Task {id} ({kind_name}, \"{title}\") may be stuck: {kind_name} is out of usage{reset}. Solace moves nothing by itself; to continue it with another CLI run: solace tasks retry {id} --kind auto"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spec(title: &str, prompt: &str) -> TaskSpec {
        TaskSpec {
            title: title.into(),
            prompt: prompt.into(),
            kind: None,
            base: None,
        }
    }

    #[test]
    fn rejects_bases_that_could_be_git_options() {
        for bad in ["", "-x", "a b", "a..b", "a\nb"] {
            let mut task = spec("t", "p");
            task.base = Some(bad.into());
            assert!(validate(&[task]).is_err(), "{bad:?}");
        }
        let mut task = spec("t", "p");
        task.base = Some("solace/b1-1-x".into());
        assert!(validate(&[task]).is_ok());
    }

    #[test]
    fn slugs_are_plain_ascii_words() {
        assert_eq!(
            slug("Corregir el botón de Añadir"),
            "corregir-el-boton-de-anadir"
        );
        assert_eq!(slug("fix 🐛 crash!!"), "fix-crash");
        assert_eq!(slug(""), "task");
        assert_eq!(slug("🐛🐛"), "task");
        let long = slug(&"palabra ".repeat(20));
        assert!(long.len() <= 30 && !long.ends_with('-'), "{long}");
    }

    #[test]
    fn branches_are_valid_git_refs() {
        for title in ["Fix  the..bug.lock", "a b", "ñandú", ".lock", "x/y"] {
            let b = branch("b1x", 2, title);
            assert!(b.starts_with("solace/b1x-2-"), "{b}");
            assert!(
                !b.contains(' ') && !b.contains("..") && !b.ends_with(".lock"),
                "{b}"
            );
        }
    }

    #[test]
    fn batch_ids_start_with_a_letter() {
        for secs in [0, 1, 1_700_000_000, u64::MAX] {
            let id = batch_id(secs);
            assert!(id.chars().next().unwrap().is_ascii_alphabetic(), "{id}");
            assert!(id.parse::<u32>().is_err());
        }
        assert_eq!(batch_id(36), "b10");
    }

    #[test]
    fn validates_counts_and_fields() {
        assert!(validate(&[]).is_err());
        assert!(validate(&vec![spec("a", "b"); MAX_TASKS + 1]).is_err());
        assert!(validate(&vec![spec("a", "b"); MAX_TASKS]).is_ok());
        assert!(validate(&[spec("a", "  ")]).is_err());
        assert!(validate(&[spec(" ", "b")]).is_err());
    }

    #[test]
    fn a_task_without_kind_parses() {
        let t: TaskSpec = serde_json::from_str(r#"{"title":"t","prompt":"p"}"#).unwrap();
        assert_eq!(t.kind, None);
        let t: TaskSpec =
            serde_json::from_str(r#"{"title":"t","prompt":"p","kind":"codex"}"#).unwrap();
        assert_eq!(t.kind.as_deref(), Some("codex"));
    }

    #[test]
    fn picks_the_kind_with_most_room() {
        assert_eq!(
            pick_kind("claude", &[("claude", Some(80.0)), ("codex", Some(10.0))]),
            "codex"
        );
        // Ties and unknowns go to the lead.
        assert_eq!(
            pick_kind("codex", &[("claude", Some(20.0)), ("codex", Some(20.0))]),
            "codex"
        );
        assert_eq!(
            pick_kind("claude", &[("claude", None), ("codex", Some(50.0))]),
            "claude"
        );
        assert_eq!(
            pick_kind(
                "antigravity",
                &[("antigravity", None), ("codex", Some(90.0))]
            ),
            "antigravity"
        );
        // Everything exhausted: still an answer, the lead's.
        assert_eq!(
            pick_kind("claude", &[("claude", Some(100.0)), ("codex", Some(100.0))]),
            "claude"
        );
        assert_eq!(pick_kind("claude", &[]), "claude");
        // A CLI with no reading may never have been signed in: anything known with room wins.
        assert_eq!(
            pick_kind("claude", &[("codex", None), ("antigravity", Some(58.0))]),
            "antigravity"
        );
        assert_eq!(
            pick_kind("claude", &[("claude", Some(98.0)), ("codex", None)]),
            "claude"
        );
    }

    #[test]
    fn worker_prompts_carry_the_essentials() {
        let tree = Tree {
            branch: "solace/b1x-1-fix-it",
            folder: "C:/repo/.solace/worktrees/b1x-1",
            top: "C:/repo",
        };
        let p = worker_prompt("b1x-1", &spec("Fix it", "do the thing"), Some(tree));
        for needle in [
            "b1x-1",
            "`solace/b1x-1-fix-it`",
            "Your folder is C:/repo/.solace/worktrees/b1x-1. Edit only inside it.",
            "paths under C:/repo, use the same relative path",
            "npx -y skills find",
            "do the thing",
            "solace task done --summary '",
            "solace task ask",
            "--summary-file",
        ] {
            assert!(p.contains(needle), "{needle} missing from {p}");
        }
        assert!(!p.contains('$'));
        assert!(p.to_lowercase().contains("do not install"));
        let shared = worker_prompt("b1x-2", &spec("t", "p"), None);
        assert!(shared.contains("Other agents edit this folder") && !shared.contains("worktree"));
    }

    #[test]
    fn checks_come_from_the_config_or_the_project() {
        let none = |_: &str| None::<String>;
        let configured =
            |f: &str| (f == "checks.toml").then(|| "commands = [\"make ci\", \" \"]".into());
        assert_eq!(checks(configured, none), vec!["make ci".to_string()]);
        let off = |f: &str| (f == "checks.toml").then(|| "commands = []".into());
        let cargo = |f: &str| (f == "Cargo.toml").then(String::new);
        assert!(
            checks(off, cargo).is_empty(),
            "an empty list turns checks off"
        );
        let node = |f: &str| match f {
            "package.json" => Some(
                r#"{"scripts":{"test":"vitest run","lint":"biome check","dev":"vite"}}"#.into(),
            ),
            "pnpm-lock.yaml" => Some(String::new()),
            _ => None,
        };
        assert_eq!(checks(none, node), vec!["pnpm run lint", "pnpm run test"]);
        let placeholder = |f: &str| {
            (f == "package.json").then(|| {
                r#"{"scripts":{"test":"echo \"Error: no test specified\" && exit 1"}}"#.into()
            })
        };
        assert!(checks(none, placeholder).is_empty());
        assert_eq!(checks(none, cargo), vec!["cargo test"]);
        assert!(checks(none, none).is_empty());
    }

    #[test]
    fn overlapping_files_and_merge_order() {
        let changes = vec![
            (
                "t1".to_string(),
                vec!["a.rs".to_string(), "b.rs".to_string()],
            ),
            ("t2".to_string(), vec!["b.rs".to_string()]),
            ("t3".to_string(), vec!["c.rs".to_string()]),
        ];
        let found = overlaps(&changes);
        assert_eq!(found, vec![("t1".into(), "t2".into(), vec!["b.rs".into()])]);
        let ids: Vec<String> = ["t1", "t2", "t3"].map(String::from).to_vec();
        assert_eq!(merge_order(&ids, &found), vec!["t3", "t1", "t2"]);
    }

    #[test]
    fn a_draft_stays_a_draft_until_it_is_sent() {
        let s = Duration::from_secs;
        assert!(drafting(s(1), true));
        assert!(!drafting(s(10), true));
        assert!(drafting(s(60), false));
        assert!(drafting(s(600), false));
    }

    #[test]
    fn untold_forgets_facts_that_stop_holding() {
        let fact = |k: &str| (k.to_string(), format!("text {k}"));
        let mut told = vec!["end:a".to_string(), "end:b".to_string()];
        let facts = [fact("end:a"), fact("end:c")];
        let news = untold(&facts, &mut told);
        assert_eq!(news, vec![&fact("end:c")]);
        // b stopped holding, so it is forgotten and would be news again.
        assert_eq!(told, vec!["end:a"]);
        let again = [fact("end:a"), fact("end:b")];
        assert_eq!(untold(&again, &mut told), vec![&fact("end:b")]);
    }

    #[test]
    fn notices_are_one_line_or_a_list() {
        assert_eq!(wake_text(&["a"]), "[Solace] a");
        assert_eq!(wake_text(&["a", "b"]), "[Solace] 2 updates:\n- a\n- b");
    }

    #[test]
    fn a_stopped_worker_is_reported_with_a_way_on() {
        assert_eq!(
            ended_line("b7-2", "codex", "Fix it", "agent exited."),
            "Task b7-2 (codex, \"Fix it\") stopped: agent exited. Its branch keeps any commits; to continue it with another CLI run: solace tasks retry b7-2 --kind auto"
        );
    }

    #[test]
    fn questions_limits_retries_and_reviews_read_as_instructions() {
        assert_eq!(
            asked_line("b7-1", "codex", "Fix it", "which db?"),
            "Task b7-1 (codex, \"Fix it\") asks: which db?\nAnswer with: solace task reply b7-1 \"<answer>\""
        );
        assert_eq!(
            limit_line(
                "b7-1",
                "Codex",
                "Fix it",
                Some(Duration::from_secs(3 * 3600 + 125))
            ),
            "Task b7-1 (Codex, \"Fix it\") may be stuck: Codex is out of usage, resets in 3h 2m. Solace moves nothing by itself; to continue it with another CLI run: solace tasks retry b7-1 --kind auto"
        );
        assert!(!limit_line("b7-1", "Codex", "t", None).contains("resets in"));
        let note = retry_note(2, "codex", "out of usage", Some("abc123"));
        assert_eq!(
            note,
            "\n\nThis is attempt 2. The previous attempt, by codex, stopped: out of usage. Its commits are on your branch and any uncommitted changes are still in your folder. Start with git status and git log --oneline abc123..HEAD, keep what is good and finish the task."
        );
        assert!(!retry_note(2, "codex", "x", None).contains("git log"));
        let p = review_prompt("Fix it", "do the thing", "abc123");
        for needle in [
            "\"Fix it\":\ndo the thing",
            "git diff abc123..HEAD",
            "--no-changes",
        ] {
            assert!(p.contains(needle), "{needle} missing from {p}");
        }
    }

    #[test]
    fn the_lead_is_woken_only_when_idle_and_not_mid_message() {
        assert_eq!(wake(Some(AgentState::Idle), false), Wake::Now);
        assert_eq!(wake(Some(AgentState::Idle), true), Wake::Later);
        assert_eq!(wake(Some(AgentState::Working), false), Wake::Later);
        assert_eq!(wake(Some(AgentState::Blocked), false), Wake::Later);
        assert_eq!(wake(None, false), Wake::Skip);
        assert_eq!(
            wake_line("b7", 2, 3),
            "Every task of b7 has finished: 2 of 3 done, 1 failed or stopped. Run solace tasks wait b7 for summaries, branches and merge order; solace tasks review b7 starts a cross review by other CLIs."
        );
        assert!(wake_line("b7", 2, 2).contains("2 of 2 done. Run"));
    }
}
