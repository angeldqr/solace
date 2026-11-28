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
4. When a task finishes, Solace **checks** it (tests, lint, typecheck) and marks ✓ or ✗.
5. If two tasks touch the same files you'll see **⚠** and an alert.
6. Your agent summarizes what each task did. **Nothing is merged until you ask.**
7. When every task has finished, Solace types a **notice into your agent's pane** so it can report without polling. If you are in the middle of typing, it waits until you send your message.
8. At the end: _"Merge in the suggested order and clean up"_.

## Requirements

- The folder must be a git repository with at least one commit. Agents start from the last commit, so uncommitted changes aren't included.
- If the repository is already trusted in that CLI (Claude Code, Antigravity, Kimi Code), its worktrees **inherit the trust** and start without asking. Otherwise the agent may ask you to **trust the folder** the first time: answer in its tab and it carries on.

## One project or several?

It works very well **within one project** as long as the tasks are **independent**: they don't edit the same files or depend on each other. For chained tasks ("first the model, then the API that uses it"), ask for them in order or give them to one agent. If two tasks end up touching the same thing, Solace warns you and suggests a merge order.
