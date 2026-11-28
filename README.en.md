<p align="center">
  <img src="public/solace.png" alt="Solace logo, the SL monogram" width="88" height="88">
</p>

<h1 align="center">Solace</h1>

<p align="center">
  <strong>The terminal for working with several AI agents at once.</strong><br>
  Claude Code, Codex, Antigravity, Kimi Code, OpenCode and more, in tabs. Solace knows what each one is doing, how much of your limit is left, and splits the work between them.
</p>

<p align="center">
  <a href="https://github.com/angeldqr/solace/releases/latest"><strong>Download</strong></a> ·
  <a href="#installation">Installation</a> ·
  <a href="#solace-tasks">Solace Tasks</a> ·
  <a href="#report-a-problem">Report a problem</a> ·
  <a href="README.md">Español</a>
</p>

<p align="center">
  <img src="assets/readme/workspace.png" alt="Solace window with four agents in tabs (two Claude Code, Antigravity CLI and OpenCode), the sidebar with each one's status, and the project's Files panel" width="100%">
</p>

> [!NOTE]
> Solace is under active development. If something breaks or you have an idea, [open an issue](https://github.com/angeldqr/solace/issues/new/choose): every report gets read.

## What it does

- **Knows what each agent is doing.** The sidebar groups them into _Working_, _Needs you_, _Done_ and _Idle_, with a ring for the context each session uses. If one asks for permission while you're looking at another, Solace tells you with a notification and a sound.
- **Usage of all your CLIs in one meter.** The top bar shows the 5-hour, weekly or monthly limits of Claude Code, Codex, Antigravity, Kimi Code and OpenCode Go, with their reset times. The agent you're looking at comes first.
- **Splits the work.** Ask your agent to divide the tasks: each one runs in its own tab, branch and _worktree_, with the CLI you choose. When they finish, Solace tells the agent that started them.
- **Hand-off across brands.** When Claude runs out of limit, **Continue in…** opens Codex, Antigravity or OpenCode in the same folder with a note on what's done and what's left.
- **Files and Git changes.** Browse the project, read Markdown and highlighted code, and review unified or side-by-side diffs.

## Solace Tasks

Tell your agent something like:

> Split this in parallel with Solace: Codex adds tests to the date parser, OpenCode updates the installation guide, and Antigravity reviews the website copy.

1. Each task opens in a new tab, with its own branch and _worktree_ (a separate working copy). Your terminal isn't split and you keep your focus.
2. If you already trusted the repository in that CLI, the worktree inherits that trust and the agent starts without asking again.
3. When a task finishes, Solace runs the project's checks (tests, lint, types) or the ones in `.solace/checks.toml`. It flags branches that touch the same files and suggests a merge order.
4. When they're all done, the agent that split the work gets a notice in its tab instead of waiting. **You always decide what to merge.**

It all runs on the bundled `solace` command, which agents learn through their skill: open agents of any brand, send them a task, wait for the result or hand the work to another one. The [Tasks guide](src/features/help/content/en/06-tasks.md) explains when parallel work pays off.

## Supported agents

Solace launches **Claude Code, Codex, Antigravity CLI, Kimi Code, OpenCode, Qwen Code, GitHub Copilot CLI, Cursor Agent and Amp** when installed. Turn on each one's integration in **Settings → Agents** so Solace reads its exact status.

<p align="center">
  <img src="assets/readme/integrations.png" alt="Settings, Agents section, with the integration switches for Claude Code, Codex, Antigravity CLI, Kimi Code and OpenCode (interface in Spanish)" width="760">
</p>

| Agent           | Status                                             | Usage limits                 |
| --------------- | -------------------------------------------------- | ---------------------------- |
| Claude Code     | Hooks and status line, with each session's context | 5-hour and weekly            |
| Codex           | Hooks, including approval requests                 | 5-hour and weekly            |
| Antigravity CLI | Status line, with context                          | Quota per model group        |
| Kimi Code       | Hooks, including the permissions it asks for       | 5-hour, weekly and monthly\* |
| OpenCode        | Read from the screen, with context                 | OpenCode Go plan\*           |

\* Solace reads these limits from the provider's server with the sign-in its CLI already saved, only while that agent is open in Solace and its integration is on.

Integrations back up your configuration before the first change and install the skill that teaches the agent to use `solace`. Without an integration, Solace infers the status from what happens in the terminal.

## Make it yours

<table>
  <tr>
    <td width="50%"><img src="assets/readme/themes.png" alt="Settings, Appearance section: dark mode and the Solace, Graphite, Grove, Ember, Catppuccin, Rosé Pine, Tokyo Night, Kanagawa and Everforest themes"></td>
    <td width="50%"><img src="assets/readme/settings-general.png" alt="Settings, General section: language, notifications, sounds and Discord activity"></td>
  </tr>
</table>

- 13 theme families, such as Catppuccin, Rosé Pine and Tokyo Night, in light, dark or system mode. Adjust the accent, fonts, scale, contrast, glass and animation speed; import a VS Code theme or write your own CSS.
- System notifications and sounds when an agent needs you or finishes.
- Optional **Discord Rich Presence**: shows "Coding with Claude Code" and how many agents are working, never project or folder names.
- Interface and guide in English and Spanish.

## Installation

Download the installer from the [latest release](https://github.com/angeldqr/solace/releases/latest):

| System                            | Installer             |
| --------------------------------- | --------------------- |
| Windows 10/11 (x64)               | `.exe` or `.msi`      |
| macOS 11 or later (Apple Silicon) | `.dmg`                |
| Linux (x86_64)                    | `.AppImage` or `.deb` |

1. Click **+** next to **Spaces** and pick your project folder.
2. Open an agent from the arrow next to the tabs' **+** button. Each CLI is installed separately.
3. In **Settings → Agents**, turn on the integrations for the CLIs you use.

Press **F1** anytime: the built-in guide walks you through everything.

<p align="center">
  <img src="assets/readme/guide.png" alt="Solace's built-in guide open at Getting started (interface in Spanish)" width="760">
</p>

> [!TIP]
> Windows may show a SmartScreen warning ([signing status](docs/code-signing.md)) and the macOS app is not notarized ([how to open it](https://support.apple.com/en-us/102445)). On Linux, the AppImage updates itself and the `.deb` is updated manually.

## Report a problem

First search the [open issues](https://github.com/angeldqr/solace/issues). If it isn't there, pick a template (the forms are in Spanish; English is welcome):

- [Report a bug](https://github.com/angeldqr/solace/issues/new?template=bug.yml): Solace version, system, affected CLI and steps to reproduce it.
- [Suggest an improvement](https://github.com/angeldqr/solace/issues/new?template=mejora.yml): the problem you want solved and how you picture it.

Logs are in **Settings → About → Open log folder**. Remove keys, tokens, email addresses and personal paths before attaching them. To contribute code, open your pull request against `develop`.

## Privacy

Solace collects no telemetry. It connects to GitHub to check for updates (you can turn this off in **Settings → General**) and, only to read the Kimi Code and OpenCode Go limits, to those providers' servers. The agents you run follow their own policies.

<details>
<summary><strong>Build from source</strong></summary>

You'll need Node.js 24+, pnpm 10, Rust (as pinned in `rust-toolchain.toml`) and the [Tauri prerequisites](https://tauri.app/start/prerequisites/) for your system.

```sh
pnpm install --frozen-lockfile
pnpm tauri dev
```

Frontend: `pnpm lint` and `pnpm test`. Rust: `pnpm build`, `node scripts/build-cli.mjs` and `cargo test --locked --workspace`. Installer packaging lives in the [release workflow](.github/workflows/release.yml).

</details>

<p align="center"><sub><a href="CHANGELOG.md">Changelog (Spanish)</a> · <a href="LICENSE">Apache-2.0 license</a></sub></p>
