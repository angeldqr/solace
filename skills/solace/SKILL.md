---
name: solace
description: Delegate work to other AI coding agents running beside you in Solace. Use when SOLACE_ENV=1 and a task splits into parts another agent (Codex, Claude Code, Antigravity, ...) can do in parallel, or when you want a second agent to review your work, or when the user gives several independent tasks: fan them out in parallel with `solace tasks start`. Also when you near your usage or context limit and the work should continue in another CLI (`solace agent handoff`).
---

# Solace: work with other agents

You are running inside a Solace terminal (`SOLACE_ENV=1`). The `solace` command controls the
workspace around you: it opens other agents in background tabs (your screen never moves), sends them
prompts and reads their screens. Every command prints JSON.

## Start an agent and give it a task

```sh
solace agent start reviewer --kind codex
solace agent prompt reviewer "Review the diff in src/auth for bugs. Reply with a short list." --wait
```

- `agent start <name> --kind <kind>` launches the agent in a new background tab. Kinds:
  `claude`, `codex`, `antigravity`, `qwen`, `kimi`, `opencode`, `copilot`, `cursor`, `amp`.
  Add `--prompt "..."` to send a first task once the agent is ready.
- One-off delegation to any CLI: `solace agent start helper --kind opencode --prompt "..."`, then
  `solace agent wait helper`.
- `agent prompt <name> "<text>" --wait` sends the text and waits until the agent stops working,
  then returns its final `state` and the visible `screen`. The wait gives up after 110 s by
  default (under your shell tool's usual 2-minute limit) with `"timedOut": true` and exit code 2;
  then run `solace agent wait <name>` again until it finishes.
- A `state` of `blocked` means the agent is waiting for a human (a permission or a question).
  Solace refuses to send prompts to it; tell the user which pane needs them.

## Several independent tasks

When the user hands you two or more tasks that don't depend on each other ("fix these 4 bugs",
"do A, B and C"), don't do them one after another: start one worker agent per task with a single
command. Each worker gets its own git worktree and branch plus its own background tab, looks for skills that
help before it starts, and reports back when done. Use it for 2 to 8 tasks; do a single task
yourself.

Give a JSON array of `{"title", "prompt", "kind"?}`. Each prompt must stand alone: the worker
knows nothing of your conversation, so name the files, the problem and the expected result. Write
paths relative to the repository (`src/auth/login.ts`), never absolute: a worker's folder is a
worktree, not the folder you are in.

```sh
solace tasks start <<'EOF'
[
  {"title": "Fix login redirect", "prompt": "In src/auth/login.ts the redirect after login ignores ?next=. Fix it and add a test."},
  {"title": "Dark mode contrast", "prompt": "The sidebar text in dark mode fails WCAG AA. Adjust the tokens in src/theme.css.", "kind": "codex"}
]
EOF
```

On Windows PowerShell write the JSON to a file with a single-quoted here-string (piped
non-ASCII text gets mangled there):

```powershell
@'
[{"title":"Fix login","prompt":"In src/auth/login.ts ..."}]
'@ | Set-Content -Encoding utf8 $env:TEMP\tasks.json
solace tasks start --file $env:TEMP\tasks.json
```

- `--kind <kind>` sets the agent for tasks that name none (default: your own kind); `--kind auto`
  picks the one with the most room left in its usage limits. Choose `kind` per task: a different
  CLI to review another's branch, `codex` for a second opinion. A kind that isn't installed is an
  error.
- After starting a batch, tell the user what is running and END YOUR TURN. Solace types a notice
  into your pane per event, several combined in one message starting `[Solace]`: a worker asks
  you something, a worker stopped (failed or exited), a worker's CLI ran out of usage, or every
  task finished. If the user has an unsent draft in your pane the notice waits for them. Use
  `tasks wait` or `tasks list` only if the user asks or you need details.
- A worker's question reads `Task <id> (<kind>, "<title>") asks: ... Answer with: solace task reply
  <id> "<answer>"`; the answer is typed into the worker's pane when it is free.
- A worker that failed, or whose CLI ran out of usage (the notice gives the reset time when known),
  can continue with another CLI in the same worktree and branch, keeping its commits:
  `solace tasks retry <task> [--kind <kind>|auto]` (auto = the installed CLI with most room, never
  the same one). You decide; Solace never moves work by itself. Not for done tasks (use review).
- The folder must be a git repository with at least one commit; workers start from the last
  commit, so your uncommitted changes are not in their worktrees (you get a warning). In a
  folder that isn't a repository, `--shared` lets all workers edit it together; only do that if
  the user agrees.
- The reply lists each task's `id`, `branch` and `worktree`, plus warnings.
  `solace pane read <id>` shows a worker's screen.
- `solace tasks wait` blocks until all are finished and returns each task's status,
  summary and branch. It gives up after 110 s with `"timedOut": true` and exit code 2; run it
  again until it finishes. `solace tasks list` shows the state without waiting (exit code 0).
- Each worker runs in a new folder. When the repository is already trusted in that CLI, Solace
  carries the trust over to the worktree; otherwise the agent may ask the user to trust the folder
  and the worker starts by itself once they answer. Tell the user which panes (task ids and
  titles) need that, so nothing looks stuck. A worker whose agent quits shows as `closed` with
  the error `agent exited`; it goes back to running if the user starts the agent again in that pane.
- If a task's `agentState` is `blocked`, its agent is waiting for the user (a permission or a
  question): don't keep waiting. Tell the user which task (id and title) needs them and in which
  pane, then wait again once they have answered.
- Review each branch (`git log`, `git diff <base>..<branch>`), tell the user what each worker did
  and which skills they suggest (workers never install anything), and merge only when the user
  asks. Then `solace tasks clean <batch>` closes the panes and removes the worktrees. It refuses
  while a task still runs or a worktree has uncommitted work. Never add `--force` unless the user
  explicitly asks for it: it throws that work away. Branches are always kept. After Solace restarts,
  `solace tasks clean --orphans` removes leftover worktrees that belong to no running batch.
- Before a task counts as done, Solace runs the project's checks in its worktree (from
  `.solace/checks.toml` `commands = [...]`, else the package.json `typecheck`, `lint` and `test`
  scripts, `cargo test` or pytest). A worker whose checks fail gets the error from `task done`
  and fixes it; the board shows ✓ or ✗ per task. `task done` answers `"status": "checking"` at once
  when there are checks: END YOUR TURN (a failing check is typed into the worker's pane; while
  checking, `task done` and `tasks clean` refuse). `commands = []` in `.solace/checks.toml` turns
  checks off. Start the review round only on tasks whose `checks` are `true` (or `null` when the
  project has none).
- Each task lists `conflicts`: other tasks of the batch that changed the same files. `tasks wait`
  also returns `mergeOrder`, the least entangled tasks first. If two running tasks clash, tell the
  user early; when merging, follow `mergeOrder` and resolve the shared files last.
- Worktrees live in `.solace/` inside the repository, which has its own `.gitignore`. Tools that
  ignore `.gitignore` (some test runners, bundlers, searches) may need `.solace` excluded.

## Review round (agents reviewing each other)

Once `solace tasks wait` shows every worker done, one command starts the round:

```sh
solace tasks review <batch> [--kind <kind>|auto]
```

Each done task with commits is reviewed by a DIFFERENT CLI (auto = most room left), starting from
that task's branch with the standard review prompt. The reply is like `tasks start` plus `reviews`
and `skipped`. The review branch already contains the original commits: merge that one. A reviewer
that finds nothing to fix reports with `solace task done --no-changes --summary '...'`. Summarise
the findings for the user; merge only when they ask.

## Hand your work to another CLI

When you are close to your usage limit or your context is nearly full (or the user asks to "seguir
con Codex", "continue in Codex"...), hand the work over instead of stopping half-way:

```sh
solace agent handoff <your pane id or name> --to codex
```

First write a handoff note to `.solace/handoff-$SOLACE_PANE_ID.md` in your folder (goal, what is
done, what is left, files touched, decisions, how to check); then run the command. Solace starts the
other CLI in a new tab, in the same folder, and tells it to read the note and carry on.
The user can also do this from the agent list in Solace ("Continue in…"): then Solace asks you for
the note; write only that file and stop. Without a note, Solace writes one from git.

## If SOLACE_TASK_ID is set, you are a worker

Another agent started you for one task. Do only that task, in your folder (edit only inside it). If
there is a branch, commit your work on it: `task done` refuses while there are uncommitted changes
or no commits. Then run
`solace task done --summary '<what you did, files, how to verify>'` (single quotes in bash; for a
long summary or one with quotes, write it to a file and use `--summary-file <path>`). If it
answers `"status": "checking"`, END YOUR TURN: a failing check is typed into your pane (fix, commit,
report again). Add `--failed` and explain if you could not finish. If you are blocked on a
decision only the lead can make, run `solace task ask "<question>"` and END YOUR TURN: the answer
is typed into your pane. Never start other agents or tasks.

## Other commands

```sh
solace agent list                 # every agent: pane, name, kind, state
solace agent wait <name>          # wait until it is idle or blocked
solace pane read <name|id>        # the screen as text (--lines N for the last N lines)
solace pane send <name|id> "ls"   # type into a pane and press Enter (--no-enter to skip it)
solace pane split [--down]        # an empty shell next to yours (the only command that splits)
solace pane close <name|id>
solace pane list
```

## Recipes

| The user says | Do |
| --- | --- |
| "Tengo estas 4 tareas…", "do A, B and C" | One `solace tasks start` with a task each, tell the user, end your turn |
| "Que otra marca revise" | `tasks review <batch>` |
| "Un worker se quedó sin límite / falló" | `tasks retry <id> --kind auto` |
| "Pídele una segunda opinión a Codex" | `agent start second --kind codex --prompt "..."`, then `agent wait second` |
| "Sigue con Codex, se me acaba Claude" | `agent handoff $SOLACE_PANE_ID --to codex` |
| "¿Cómo van?" | `tasks list` (no waiting) and report each task's status, checks and conflicts |
| "Fusiona" / "merge them" | Merge the branches in `mergeOrder`, run the checks, then `tasks clean <batch>` |

## Good practice

- Give each agent one self-contained task with the files and the expected output format.
- Run independent tasks in parallel: start several agents, prompt them without `--wait`, then
  `agent wait` on each.
- Read results with `pane read` instead of assuming them, and close panes you no longer need.
- `pane send` types into a real shell, so it runs commands like anything you type. Don't ask the
  user to auto-approve `solace` commands without that in mind.
