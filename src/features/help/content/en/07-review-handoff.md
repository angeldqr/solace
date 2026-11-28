# Review, handoff and checks

Three things that set Solace apart.

## Cross-review

When the tasks are done, ask them to **review each other with another CLI**: Codex reviews Claude's work and vice versa.

> _"Now have Codex review Claude's branches and Claude review Codex's."_

Each reviewer starts from the branch it reviews, fixes what it finds with its own commits and reports its findings. If there's nothing to fix, it says so.

## Handoff between CLIs (⇄ Continue in…)

Running out of Claude, or about to fill the context? Don't start over.

1. Hover the agent in the left bar and click **⇄**. It lights up by itself when the agent is near its limit.
2. Pick the CLI to continue with.
3. Solace asks the current agent for a **handoff note** in `.solace/handoff-<pane>.md`: the goal, what's done, what's left and how to check it. If the agent no longer answers, Solace writes the note from git.
4. The new CLI opens in a new tab, in the same folder, reads the note and carries on.

You can also just tell the agent: _"Continue in Codex, I'm running out of Claude"_.

## Automatic checks

Before a task counts as done, Solace runs the project's checks in its worktree:

- those in `.solace/checks.toml` if it exists, for example `commands = ["pnpm test", "pnpm lint"]`;
- otherwise what it detects: package.json `typecheck`, `lint` and `test` scripts, `cargo test` or pytest.

If one fails, the agent gets the error and fixes it before reporting. To turn checks off, write `commands = []`.

## Clash warnings

While tasks run, Solace compares which files each one touches. If two overlap you'll see it on the board (⚠) and get an alert, while there's still time to steer. At the end, `tasks wait` suggests a **merge order**: the least entangled first.
