# Solace Tasks: several agents at once

When you have several **independent** tasks, instead of doing them one after another, your agent can start **one agent per task**, each in its own branch and folder (a git _worktree_), so they don't step on each other.

## How to ask

Just tell your agent in your own words:

> _"I have these 4 tasks: (1) fix the login redirect in src/auth/login.ts, (2) raise dark-mode contrast, (3) add tests to the date parser, (4) update the README. Split them in parallel with Solace."_

Useful variations:

- _"…use Codex for 2 and 4"_: picks the CLI per task.
- _"…pick the CLI with the most room left"_: uses `--kind auto`.
- _"…then have them review each other"_: adds a review round.

## What happens

1. A `Tasks · <batch>` group appears under **Agents**, with one row per task and a progress bar.
2. Each task opens in its own **background tab** (your screen doesn't move) with its own branch `solace/<batch>-<n>-…` in `.solace/worktrees/` (ignored by git).
3. Before starting, each agent looks for skills that help. It only **suggests** new ones; it never installs anything.
4. When a task finishes, Solace **checks** it (tests, lint, typecheck) in the background and marks ✓ or ✗. The worker ends its turn meanwhile; if something fails, Solace types the error into its pane and it fixes it, commits and reports again.
5. If two tasks touch the same files you'll see **⚠** and an alert.
6. Your agent summarizes what each task did. **Nothing is merged until you ask.**
7. Solace types a **notice into your agent's pane** per event (several combined in one message starting with `[Solace]`): a worker asks something, a worker stopped (failed or exited), a worker's CLI ran out of usage, or every task finished. That way it reports without polling. Solace never types into a pane where you have an unsent draft: the notice waits (the Crew panel says so) until you send it or clear it with Ctrl+C. If the lead agent is gone, you get a desktop notification instead.
8. At the end: _"Merge in the suggested order and clean up"_.

## The Crew panel

A tab in the right panel: the people-icon button in the top bar, "Open in the Crew panel" on the sidebar task board, or the command palette. It shows each batch as a thread: which CLI works on what, worker questions with an inline reply box, checks, and failures with **Retry with…**. It also has **Cross-review** and **Clean up** buttons.

## Questions, retries and leftovers

- A worker can ask with `solace task ask` and end its turn; the lead agent (or you, in the Crew panel) answers and the answer is typed into its pane when it is free.
- If a worker fails or runs out of usage, **you decide** whether to continue with another CLI (`solace tasks retry`): Solace never moves work by itself.
- If worktrees of a batch are left after Solace restarts, `solace tasks clean --orphans` removes them (branches are kept).

## Requirements

- The folder must be a git repository with at least one commit. Agents start from the last commit, so uncommitted changes aren't included.
- If the repository is already trusted in that CLI (Claude Code, Antigravity, Kimi Code), its worktrees **inherit the trust** and start without asking. Otherwise the agent may ask you to **trust the folder** the first time: answer in its tab and it carries on.

## One project or several?

It works very well **within one project** as long as the tasks are **independent**: they don't edit the same files or depend on each other. For chained tasks ("first the model, then the API that uses it"), ask for them in order or give them to one agent. If two tasks end up touching the same thing, Solace warns you and suggests a merge order.
