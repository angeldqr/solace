<p align="center"><img src="public/solace.png" alt="SL monogram" width="96" height="96"></p>

<h1 align="center">Solace</h1>

<p align="center">A desktop terminal for working with multiple AI coding agents in one project.</p>

<p align="center">
  <a href="https://github.com/angeldqr/solace/releases/latest"><strong>Download Solace</strong></a>
  · <a href="#installation">Installation</a>
  · <a href="#solace-tasks">Solace Tasks</a>
  · <a href="README.md">Español</a>
</p>

Run agents in tabs or split panes. The sidebar shows which one is working, which needs your permission, and which has finished. For independent tasks, **Solace Tasks** gives each agent its own Git branch and leaves the merge up to you.

<p align="center"><img src="assets/readme/appearance-rose-pine.png" alt="Solace appearance settings with Rosé Pine selected in dark mode" width="820"></p>

## Installation

Download the installer from the [latest release](https://github.com/angeldqr/solace/releases/latest).

| System | Installer |
| --- | --- |
| Windows 10/11 (x64) | `.exe` or `.msi` |
| macOS 11 or later (Apple Silicon) | `.dmg` |
| Linux (x86_64) | `.AppImage` or `.deb` |

1. Click **+** next to **Spaces** and pick your project folder.
2. Open a terminal or choose an installed agent from the arrow next to the tabs' **+** button. Install and configure the CLIs you want to use separately.
3. In **Settings → Agents**, enable the integrations you use. Press **F1** anytime to open the built-in guide in English or Spanish.

Windows installers may trigger a SmartScreen warning; see the [signing status](docs/code-signing.md). The macOS app is not notarized; if Gatekeeper blocks it, see [Apple's guide to opening apps from unidentified developers](https://support.apple.com/en-us/102445). On Linux, the AppImage supports automatic updates; the `.deb` must be updated manually.

[Screenshot of the built-in guide](assets/readme/getting-started.png) · [Troubleshooting](src/features/help/content/en/10-troubleshooting.md)

## The workspace

- **Terminals grouped by project.** Each space remembers its folder, tabs, and splits. For Git projects, the sidebar also shows the current branch. Choose a shell, resize panes, and reach commands from the palette (`Ctrl+Shift+P`).
- **Agent status and alerts.** The sidebar groups agents into **Working**, **Needs you**, **Done**, and **Idle**. Configure Windows notifications and sounds when an agent needs attention or finishes away from the active pane.
- **Usage and context.** When the CLI provides the data, Solace shows how much context each session is using. The usage meter shows available Claude and Codex limits, reset times, and today's token counts. Select a session to jump to its pane.
- **Handoff between agents.** Use **Continue in…** to open another CLI in the same folder with a note covering the goal, progress, and remaining work. The button is highlighted as certain usage or context limits approach.
- **Files and Git changes.** Browse the project and open rendered Markdown, highlighted source code, and images. Review unified or split diffs, ignore whitespace changes, and compare before-and-after images.

[See the Files panel with the Solace repository open](assets/readme/project-files.png)

## Solace Tasks

In a Git project with at least one commit, try asking your agent:

> Run these two tasks in parallel with Solace: add tests for the date parser and update the installation guide. Use Codex for the tests and summarize what changed on each branch.

1. Each task opens its own pane, branch, and *worktree* (a separate working folder). Agents start at the last commit, so uncommitted changes are not included.
2. The task board shows progress and verification results. Solace runs the checks it detects in the project or the commands you specify in `.solace/checks.toml`. If a check fails, the agent gets the error.
3. If tasks edit the same files, Solace flags the overlap and suggests a merge order. You can ask for a second round so one agent reviews another's branch. **You decide what to merge.**

![Solace Tasks board showing two tasks for this README completed with passing checks.](assets/readme/task-board.png)

The bundled [`solace` command](src/features/help/content/en/05-solace-command.md) opens panes, launches agents, and tracks batches. The [Tasks guide](src/features/help/content/en/06-tasks.md) shows how to select a CLI per task and when parallel work makes sense.

## Agents and integrations

Solace can launch **Claude Code, Codex, Antigravity CLI, Kimi Code, OpenCode, Qwen Code, GitHub Copilot CLI, Cursor Agent, and Amp** when installed. Agent detection inside WSL on Windows is experimental.

| Agent | Integration data |
| --- | --- |
| Claude Code | Status through hooks; context and 5-hour and weekly limits through the status line. |
| Codex | Status through hooks, including approval prompts. Run `/hooks` in Codex to approve them after enabling the integration. |
| Antigravity CLI | Status and context through the status line. |
| Kimi Code | Status and approval prompts through hooks. |
| OpenCode | Status and context read from the screen; the integration installs the Solace skill. |

Integrations add their own entries, back up the configuration before the first change, and install the skill that teaches agents to use `solace`. When direct signals aren't available, Solace estimates agent status from terminal activity.

[See Settings → Agents](assets/readme/agent-integrations.png)

## Appearance and Discord

Choose from 13 theme families, including **Catppuccin**, **Rosé Pine**, and **Tokyo Night**, with palettes for the interface and terminal. Follow the system theme or choose light or dark mode. Adjust the accent color, fonts, interface scale, contrast, glass opacity, and animation speed. You can import a VS Code theme, edit a theme, or apply custom CSS. The terminal has separate controls for its font, line spacing, and cursor.

**Discord Rich Presence** shows which agent you're using, for example “Coding with Claude Code,” and how many agents are working. It requires Discord to be open and can be turned off in [Settings → General → Discord](assets/readme/discord-settings.png). Project names and folder paths aren't shown.

Solace does not collect usage telemetry. You can turn off automatic GitHub update checks in **Settings → General** or check manually in **About**. The agents you run follow their own privacy policies.

## Report a bug or suggest an improvement

**Solace is under active development.** If you find a bug or have an idea, search [GitHub Issues](https://github.com/angeldqr/solace/issues) and [open an issue](https://github.com/angeldqr/solace/issues/new/choose) if there isn't one yet. The forms are in Spanish; reports in English are welcome. You don't need a pull request to send feedback.

For a bug, include your Solace version, operating system, affected CLI, and reproduction steps. Find logs in **Settings → About → Open log folder**. Remove keys, tokens, email addresses, and personal paths before attaching them. For code contributions, open your pull request against `develop`.

<details>
<summary>Build from source</summary>

You'll need Node.js 24+, pnpm 10, Rust (as pinned in `rust-toolchain.toml`), and the [Tauri prerequisites](https://tauri.app/start/prerequisites/) for your system.

```sh
pnpm install --frozen-lockfile
pnpm tauri dev
pnpm tauri build --no-bundle
```

For frontend checks, run `pnpm lint` and `pnpm test`. For Rust tests, first run `pnpm build` and `node scripts/build-cli.mjs`, then `cargo test --locked --workspace`. See the [release workflow](.github/workflows/release.yml) for installer packaging.

</details>

[Changelog (Spanish)](CHANGELOG.md) · [Apache-2.0 license](LICENSE)
