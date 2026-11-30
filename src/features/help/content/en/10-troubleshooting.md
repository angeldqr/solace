# Troubleshooting

**An agent shows "Working" but it's waiting.** Turn on its integration in _Settings > Agents_. Without it, Solace guesses the state from the screen.

**Codex doesn't report its state.** Open Codex and type `/hooks` to approve Solace's hooks.

**The context ring shows —.** That's right after `/compact`. It updates with the next reply, or at once if you type `/context`.

**A task is stuck on "Needs you".** Its agent is waiting for you, almost always to trust the folder or for a permission. Click the task, answer in its pane, and it carries on.

**"Checks failed".** The agent got the error and should fix it. If your project's checks don't apply, adjust them in `.solace/checks.toml`.

**A batch won't clean up.** Solace refuses while a task is still running or has uncommitted changes, so no work is lost. Branches are always kept. If it says something still uses a task's files, close the editor, terminal or dev server open in that folder and clean up again.

**A batch's worktrees are left after restarting Solace.** Run `solace tasks clean --orphans`: it removes the worktrees under `.solace/worktrees` that belong to no running batch and keeps the branches. Busy ones are reported.

**Discord shows nothing.** Discord must be open, with the option on in _Settings > General_. The same place tells you whether Solace is connected.

**Something broke in the interface.** Click _Reload_: your terminals keep running. Logs are in _Settings > About > Open log folder_.
