# Integrations

_Settings > Agents_ has a switch per CLI. Turning it on:

1. Makes the CLI report its **exact state** to Solace, not just what its screen shows.
2. Installs the **Solace skill**, which teaches the agent the `solace` command to open panes, start other agents and split tasks.

| CLI                 | What it installs                                         | What you get                                            |
| ------------------- | -------------------------------------------------------- | ------------------------------------------------------- |
| **Claude Code**     | Hooks and status line in `~/.claude/settings.json`       | Exact state, context, and your 5-hour and weekly limits |
| **Codex**           | Hooks in `~/.codex/hooks.json`                           | Exact state, including approval prompts                 |
| **Antigravity CLI** | Status line in `~/.gemini/antigravity-cli/settings.json` | Exact state, context and quota                          |
| **Kimi Code**       | Hooks in `~/.kimi-code/config.toml`                      | Exact state, including permissions                      |
| **OpenCode**        | The skill in `~/.config/opencode/skills`                 | State and context read from its screen                  |

Antigravity reports its quota through the status line. For **Kimi Code** and **OpenCode Go**, while the agent runs in a Solace pane with its integration on, Solace asks that provider's own server for your plan limits every 5 minutes, with the sign-in the CLI already saved.

**Your configuration is respected.** Solace adds only its own entries, keeps a backup of the file before the first change, never rewrites a file it can't read, and puts things back when you switch the integration off or uninstall.

> **Codex:** for safety, Codex doesn't run new hooks until you approve them. Open it once and type `/hooks`.
