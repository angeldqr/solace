# The `solace` command

Every Solace terminal has a `solace` command. Mostly **your agents** use it (thanks to the skill), but you can too. Everything answers in JSON.

## Agents

| Command                                                 | What it does                                                                                   |
| ------------------------------------------------------- | ---------------------------------------------------------------------------------------------- |
| `solace agent start reviewer --kind codex`              | Opens Codex in a new background tab, named "reviewer". `--prompt "..."` gives it a first task. |
| `solace agent prompt reviewer "Review src/auth" --wait` | Sends a message and waits until it's done; returns its screen.                                 |
| `solace agent wait reviewer`                            | Waits until it is idle or needs you.                                                           |
| `solace agent list`                                     | Every agent: pane, name, kind, state.                                                          |
| `solace agent handoff <pane> --to codex`                | Hands the work to another CLI (see _Handoff_).                                                 |

Kinds: `claude`, `codex`, `antigravity`, `kimi`, `opencode`, `qwen`, `copilot`, `cursor`, `amp`.

## Panes

| Command                         | What it does                                                      |
| ------------------------------- | ----------------------------------------------------------------- |
| `solace pane list`              | Lists panes.                                                      |
| `solace pane split --down`      | Opens an empty shell next to yours.                               |
| `solace pane read 4 --lines 40` | Reads a pane's screen as text.                                    |
| `solace pane send 4 "npm test"` | Types into a pane and presses Enter (`--no-enter` to skip Enter). |
| `solace pane close 4`           | Closes a pane.                                                    |

## Parallel tasks

| Command                               | What it does                                                                             |
| ------------------------------------- | ---------------------------------------------------------------------------------------- |
| `solace tasks start`                  | Starts one agent per task (reads JSON). See _Solace Tasks_.                              |
| `solace tasks wait`                   | Waits until they finish and returns their summaries.                                     |
| `solace tasks list`                   | Shows progress without waiting.                                                          |
| `solace tasks clean <batch>`          | Closes the panes and removes the worktrees; branches are kept.                           |
| `solace tasks clean --orphans`        | Removes leftover worktrees that belong to no running batch.                              |
| `solace tasks retry <task>`           | Continues a task with another CLI (`--kind <kind>` or `auto`), same worktree and branch. |
| `solace tasks review [<batch>]`       | Cross-review round: another CLI reviews each task (`--kind <kind>` or `auto`).           |
| `solace task done --summary '...'`    | Used by a worker agent to report back.                                                   |
| `solace task ask "<question>"`        | A worker asks the lead agent something.                                                  |
| `solace task reply <task> "<answer>"` | The lead agent (or you, from the Crew panel) answers a worker.                           |

> **Security:** only Solace panes can use the command (each with its own token). A task's worker can only report or ask its lead a question; it can't type into your terminals.
